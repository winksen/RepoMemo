import { useCallback, useEffect, useRef, useState, type RefObject } from "react";

/** Within this many pixels of the end (a few lines) the reader counts as being at the bottom. */
export const NEAR_END_PX = 80;

/**
 * A thread that follows new content only while the reader is at its end (V0.11.54). `messages` counts what has been said;
 * `chat` names the thread, and another thread starts at its end. When the reader has scrolled up, `unseen` counts the
 * messages that arrived since and `jump` takes them to the latest.
 */
export function useFollowThread(thread: RefObject<HTMLElement | null>, end: RefObject<HTMLElement | null>, messages: number, chat: string | null, busy: boolean) {
  const [away, setAway] = useState(false);
  const [unseen, setUnseen] = useState(0);
  const following = useRef(true);
  const seen = useRef(0);
  const count = useRef(messages);
  count.current = messages;

  const toEnd = useCallback(() => { end.current?.scrollIntoView({ block: "end", behavior: "smooth" }); }, [end]);
  const follow = useCallback(() => {
    following.current = true;
    seen.current = count.current;
    setAway(false);
    setUnseen(0);
  }, []);

  useEffect(() => {
    let last = new WeakMap<Element, number>();
    function onScroll(event: Event) {
      const box = thread.current;
      const marker = end.current;
      const scrolled = event.target instanceof Element ? event.target : document.scrollingElement;
      // Only what holds the thread moves it, or the thread itself.
      if (!box || !marker || !scrolled || !(scrolled.contains(box) || scrolled === box)) return;
      const before = last.get(scrolled);
      last.set(scrolled, scrolled.scrollTop);
      const distance = marker.getBoundingClientRect().top - Math.min(box.getBoundingClientRect().bottom, window.innerHeight);
      if (distance <= NEAR_END_PX) follow();
      // Moving up leaves the end; the page's own smooth scroll only moves down.
      else if (before === undefined || scrolled.scrollTop < before) { following.current = false; setAway(true); }
    }
    document.addEventListener("scroll", onScroll, true);
    return () => { document.removeEventListener("scroll", onScroll, true); last = new WeakMap(); };
  }, [thread, end, follow]);

  useEffect(() => { follow(); }, [chat, follow]);
  useEffect(() => {
    if (following.current) { seen.current = messages; toEnd(); }
    else setUnseen(Math.max(0, messages - seen.current));
  }, [messages, busy, toEnd]);

  const jump = useCallback(() => { follow(); toEnd(); }, [follow, toEnd]);
  return { away, unseen, jump, follow };
}

/** The words on the button that takes the reader to the end. */
export function jumpLabel(unseen: number): string {
  if (unseen === 0) return "Jump to latest";
  return `Jump to latest (${unseen} new)`;
}
