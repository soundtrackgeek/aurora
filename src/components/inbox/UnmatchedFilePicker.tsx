import { Check, ChevronDown } from "lucide-react";
import { useEffect, useId, useLayoutEffect, useRef, useState, type KeyboardEvent } from "react";
import type { InboxTrack } from "../../inbox";

export interface UnmatchedFileOption {
  localIndex: number;
  track: InboxTrack;
}

// Without the Popover API (older WebViews, jsdom) the list stays a fixed element and closes on outside presses.
const supportsPopover = typeof HTMLElement !== "undefined" && "showPopover" in HTMLElement.prototype;

function trackPosition(track: InboxTrack): string {
  if (track.trackNumber === null) return "";
  const number = String(track.trackNumber).padStart(2, "0");
  return track.discNumber !== null ? `${track.discNumber}-${number}` : number;
}

/**
 * Picks the local file for an unresolved release track. The list is an in-page popover in the top layer
 * rather than a native <select>, whose OS popup does not always open inside the desktop WebView.
 */
export function UnmatchedFilePicker({ label, options, value, onChange }: {
  label: string;
  options: readonly UnmatchedFileOption[];
  value: number | null;
  onChange: (localIndex: number | null) => void;
}) {
  const [open, setOpen] = useState(false);
  const openRef = useRef(false);
  const reopenSuppressed = useRef(false);
  const buttonRef = useRef<HTMLButtonElement>(null);
  const listRef = useRef<HTMLDivElement>(null);
  const listId = useId();
  const selected = options.find((option) => option.localIndex === value) ?? null;

  useEffect(() => { openRef.current = open; }, [open]);

  useLayoutEffect(() => {
    const list = listRef.current;
    const button = buttonRef.current;
    if (!open || !list || !button) return;
    const rect = button.getBoundingClientRect();
    const spaceBelow = window.innerHeight - rect.bottom - 8;
    const spaceAbove = rect.top - 8;
    const placeAbove = spaceBelow < 200 && spaceAbove > spaceBelow;
    const maxHeight = Math.max(120, Math.min(320, placeAbove ? spaceAbove : spaceBelow));
    list.style.left = `${Math.max(8, rect.left)}px`;
    list.style.minWidth = `${rect.width}px`;
    list.style.maxHeight = `${maxHeight}px`;
    list.style.top = placeAbove ? "" : `${rect.bottom + 2}px`;
    list.style.bottom = placeAbove ? `${window.innerHeight - rect.top + 2}px` : "";
    try { list.showPopover?.(); } catch { /* Already shown. */ }
    const current = list.querySelector<HTMLElement>('[aria-selected="true"]') ?? list.querySelector<HTMLElement>('[role="option"]');
    current?.focus({ preventScroll: true });
    current?.scrollIntoView?.({ block: "nearest" });

    const onToggle = (event: Event) => { if ((event as ToggleEvent).newState === "closed") setOpen(false); };
    // The list is placed against the button, so it closes rather than drifting when anything scrolls.
    const onScroll = (event: Event) => { if (!list.contains(event.target as Node)) setOpen(false); };
    const onResize = () => setOpen(false);
    const onOutsidePointer = (event: PointerEvent) => {
      const target = event.target as Node;
      if (!list.contains(target) && !button.contains(target)) setOpen(false);
    };
    if (!supportsPopover) document.addEventListener("pointerdown", onOutsidePointer, true);
    list.addEventListener("toggle", onToggle);
    window.addEventListener("scroll", onScroll, true);
    window.addEventListener("resize", onResize);
    return () => {
      document.removeEventListener("pointerdown", onOutsidePointer, true);
      list.removeEventListener("toggle", onToggle);
      window.removeEventListener("scroll", onScroll, true);
      window.removeEventListener("resize", onResize);
      try { list.hidePopover?.(); } catch { /* Already hidden. */ }
    };
  }, [open]);

  function choose(localIndex: number | null) {
    onChange(localIndex);
    setOpen(false);
    buttonRef.current?.focus();
  }

  function onListKeyDown(event: KeyboardEvent<HTMLDivElement>) {
    if (event.key === "Escape") {
      // Keep Escape from also closing the whole auto-tagger.
      event.preventDefault();
      event.stopPropagation();
      setOpen(false);
      buttonRef.current?.focus();
      return;
    }
    if (event.key === "Tab") { setOpen(false); return; }
    if (!["ArrowDown", "ArrowUp", "Home", "End"].includes(event.key)) return;
    event.preventDefault();
    const items = [...(listRef.current?.querySelectorAll<HTMLElement>('[role="option"]') ?? [])];
    const index = items.indexOf(document.activeElement as HTMLElement);
    const next = event.key === "Home" ? 0
      : event.key === "End" ? items.length - 1
      : event.key === "ArrowDown" ? Math.min(items.length - 1, index + 1)
      : Math.max(0, index - 1);
    items[next]?.focus();
  }

  return <div className="inbox-file-picker">
    <button
      ref={buttonRef}
      type="button"
      role="combobox"
      aria-label={label}
      aria-haspopup="listbox"
      aria-expanded={open}
      aria-controls={open ? listId : undefined}
      className="inbox-file-picker__button"
      title={selected?.track.fileName}
      onPointerDown={() => { reopenSuppressed.current = openRef.current; }}
      onClick={() => {
        // Pressing the button while open light-dismisses the popover first; do not reopen it.
        if (reopenSuppressed.current) { reopenSuppressed.current = false; setOpen(false); return; }
        setOpen((current) => !current);
      }}
      onKeyDown={(event) => { if (event.key === "ArrowDown" || event.key === "ArrowUp") { event.preventDefault(); setOpen(true); } }}
    >
      <span>{selected ? selected.track.fileName : "Choose unmatched file"}</span>
      <ChevronDown aria-hidden="true" />
    </button>
    {open ? <div ref={listRef} id={listId} className="inbox-file-picker__list" role="listbox" aria-label={label} popover={supportsPopover ? "auto" : undefined} onKeyDown={onListKeyDown}>
      <button type="button" role="option" aria-selected={selected === null} className="inbox-file-picker__clear" onClick={() => choose(null)}>Choose unmatched file</button>
      {options.length === 0 ? <p className="inbox-file-picker__empty">No unmatched local files left.</p> : null}
      {options.map(({ localIndex, track }) => <button
        key={track.path}
        type="button"
        role="option"
        aria-selected={localIndex === value}
        title={track.fileName}
        onClick={() => choose(localIndex)}
      >
        <span className="inbox-file-picker__position">{trackPosition(track)}</span>
        <span className="inbox-file-picker__name">{track.fileName}</span>
        {localIndex === value ? <Check aria-hidden="true" /> : null}
      </button>)}
    </div> : null}
  </div>;
}
