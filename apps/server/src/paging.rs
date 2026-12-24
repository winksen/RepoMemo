//! Pages of a list (V0.12.162). Without `limit` a list answers everything in the order the app shows, as it always did. With it, the
//! entries come in the order of their ids, which nobody can change: a script that follows `X-Next-Cursor` to the end meets each
//! entry that was there throughout exactly once, whatever is added, renamed or removed meanwhile.

use crate::*;

/// The most entries of one page.
const PAGE_MAX: usize = 500;

#[derive(Debug, Default, Deserialize)]
pub(crate) struct ListPage {
    /// Entries in a page, 1 to 500; without it the whole list is answered.
    #[serde(default)]
    pub(crate) limit: Option<usize>,
    /// The `X-Next-Cursor` of the page before.
    #[serde(default)]
    pub(crate) cursor: Option<String>,
}

impl ListPage {
    /// The page of `entries` that was asked for, with the total and the cursor of the next one.
    // shortcut: the whole list is read for each page, move the limit into the query when a list passes 100,000 entries.
    pub(crate) fn of<T>(
        &self,
        mut entries: Vec<T>,
        id: impl Fn(&T) -> &String,
    ) -> Result<(HeaderMap, Json<Vec<T>>), ApiError> {
        let mut headers = HeaderMap::new();
        headers.insert(
            HeaderName::from_static("x-total-count"),
            HeaderValue::from(entries.len()),
        );
        if self.limit.is_none() && self.cursor.is_none() {
            return Ok((headers, Json(entries)));
        }
        let limit = self.limit.unwrap_or(PAGE_MAX).clamp(1, PAGE_MAX);
        entries.sort_unstable_by(|left, right| id(left).cmp(id(right)));
        if let Some(cursor) = &self.cursor {
            entries.drain(..entries.partition_point(|entry| id(entry) <= cursor));
        }
        let more = entries.len() > limit;
        entries.truncate(limit);
        if let Some(last) = entries.last().filter(|_| more) {
            headers.insert(
                HeaderName::from_static("x-next-cursor"),
                HeaderValue::try_from(id(last)).map_err(ApiError::internal)?,
            );
        }
        Ok((headers, Json(entries)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ten_thousand_entries_come_in_pages_with_none_missing_or_repeated() {
        // Ids out of order, as a list sorted by name has them.
        let id = |number: usize| format!("{:05}", number * 7_919 % 10_007);
        let mut entries: Vec<String> = (0..10_000).map(id).collect();
        let whole = ListPage::default().of(entries.clone(), |entry| entry).unwrap();
        assert_eq!(whole.1 .0, entries, "without a limit the order is the list's own");
        assert!(!whole.0.contains_key("x-next-cursor"));

        let mut met: Vec<String> = Vec::new();
        let mut page = ListPage {
            limit: Some(300),
            cursor: None,
        };
        loop {
            let (headers, Json(listed)) = page.of(entries.clone(), |entry| entry).unwrap();
            assert!(listed.len() <= 300);
            met.extend(listed);
            let Some(next) = headers.get("x-next-cursor") else {
                break;
            };
            page.cursor = Some(next.to_str().unwrap().to_owned());
            // The entry the cursor names is gone by the time of the next page, and one is added before it.
            entries.retain(|entry| Some(entry) != page.cursor.as_ref());
            entries.push("00000-new".to_owned());
        }
        let mut each = met.clone();
        each.dedup();
        assert_eq!(each.len(), 10_000);
        assert_eq!(met.len(), 10_000);
    }
}
