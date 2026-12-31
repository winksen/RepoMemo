import { useEffect, useId, useState, type KeyboardEvent } from "react";
import { SearchField } from "../../components/ui/search-field";

export interface SettingMatch {
  id: string;
  label: string;
  /** Where it is: its group, or that it is a screen of its own. */
  place: string;
  /** The screen it opens. */
  section: string;
  /** The setting to bring into view there. */
  setting?: string;
}

/** A search that lists the settings matching what is typed, under the field: arrows move, Enter opens, Escape clears. */
export function SettingSearch({ matches, onChoose, onValueChange, value }: { matches: SettingMatch[]; onChoose: (match: SettingMatch) => void; onValueChange: (value: string) => void; value: string }) {
  const listId = useId();
  const [focused, setFocused] = useState(false);
  const [active, setActive] = useState(0);
  useEffect(() => setActive(0), [value]);
  const open = focused && value.trim() !== "";

  function onKeyDown(event: KeyboardEvent<HTMLInputElement>) {
    if (!open || !matches.length) return;
    if (event.key === "ArrowDown" || event.key === "ArrowUp") {
      event.preventDefault();
      setActive((current) => (current + (event.key === "ArrowDown" ? 1 : matches.length - 1)) % matches.length);
    } else if (event.key === "Enter") {
      event.preventDefault();
      onChoose(matches[active]);
    }
  }

  return <div className="rm-system-find" onBlur={() => setFocused(false)} onFocus={() => setFocused(true)}>
    <SearchField aria-activedescendant={open && matches[active] ? `${listId}-${active}` : undefined} aria-controls={listId} aria-expanded={open} aria-label="Find a setting" onKeyDown={onKeyDown} onValueChange={onValueChange} placeholder="Find a setting" role="combobox" value={value} />
    {open ? <div aria-label="Matching settings" className="rm-system-find-list" id={listId} role="listbox">
      {matches.map((match, index) => (
        // a11y-allow: options are chosen from the search field (aria-activedescendant, Enter); the click is for the mouse
        <div aria-selected={index === active} className="rm-combobox-option" data-active={index === active ? "" : undefined} id={`${listId}-${index}`} key={match.id} onClick={() => onChoose(match)} onMouseDown={(event) => event.preventDefault()} onMouseMove={() => setActive(index)} role="option">
          <span className="rm-combobox-option-text"><span>{match.label}</span><small>{match.place}</small></span>
        </div>
      ))}
      {matches.length ? null : <p className="rm-combobox-empty">No setting matches</p>}
    </div> : null}
  </div>;
}
