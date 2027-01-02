// One read answers the triggers of a short while.
//
// The first trigger reads at once and opens the window. A trigger inside it
// may be about something that read has already seen, or about something newer;
// one that could be newer asks for a read when the window closes.

export class RefreshWindow {
  readonly #lengthMs: number;
  #openedAt: number | null = null;
  #closing: ReturnType<typeof setTimeout> | undefined;

  constructor(lengthMs: number) {
    this.#lengthMs = lengthMs;
  }

  #remainingMs(): number {
    if (this.#openedAt === null) return 0;
    // The clock may be set back; never wait longer than one window.
    const elapsed = Math.max(0, Date.now() - this.#openedAt);
    return Math.max(0, this.#lengthMs - elapsed);
  }

  /** Whether a read started so recently that a trigger can ride on it. */
  isOpen(): boolean {
    return this.#remainingMs() > 0;
  }

  /** A read starts now. It also answers a read still waiting for the close. */
  open(): void {
    this.#cancelClosing();
    this.#openedAt = Date.now();
  }

  /** Calls `read` once when the window closes, however often it is asked. */
  whenClosed(read: () => void): void {
    if (this.#closing !== undefined) return;
    this.#closing = setTimeout(() => {
      this.#closing = undefined;
      read();
    }, this.#remainingMs());
  }

  /** Forgets the last read and any read waiting for the close. */
  reset(): void {
    this.#cancelClosing();
    this.#openedAt = null;
  }

  #cancelClosing(): void {
    clearTimeout(this.#closing);
    this.#closing = undefined;
  }
}
