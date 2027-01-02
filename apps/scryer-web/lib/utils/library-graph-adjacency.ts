// The links between drawn nodes, kept off the renderer. The view asks only
// which links touch a node, so each node's are one run of a flat array. That
// is rebuilt on every neighbourhood fold, in the middle of a zoom, where a map
// per node costs tens of milliseconds.

const NO_LINKS = new Uint32Array(0);

export class GraphAdjacency<E extends { from: string; to: string }> {
  private readonly slots = new Map<string, number>();
  private readonly links: readonly E[];
  /** Node `i` has the entries of `touching` from `starts[i]` to `ends[i]`. */
  private readonly starts: Uint32Array;
  private readonly ends: Uint32Array;
  /** Places in `links`, in their order for each node. */
  private readonly touching: Uint32Array;

  /** Links two nodes once, by the first link given for the pair; a repeat, a
   * self-link or a link to an unknown node is ignored. */
  constructor(nodes: Iterable<string> = [], links: readonly E[] = []) {
    for (const node of nodes)
      if (!this.slots.has(node)) this.slots.set(node, this.slots.size);
    this.links = links;
    const count = this.slots.size;
    const from = new Int32Array(links.length);
    const to = new Int32Array(links.length);
    this.starts = new Uint32Array(count + 1);
    links.forEach((link, index) => {
      const a = this.slots.get(link.from) ?? -1;
      const b = this.slots.get(link.to) ?? -1;
      const usable = a >= 0 && b >= 0 && a !== b;
      from[index] = usable ? a : -1;
      to[index] = b;
      if (!usable) return;
      this.starts[a + 1] += 1;
      this.starts[b + 1] += 1;
    });
    for (let slot = 0; slot < count; slot += 1)
      this.starts[slot + 1] += this.starts[slot];
    this.ends = this.starts.slice(0, count);
    this.touching = new Uint32Array(this.starts[count]);
    for (let index = 0; index < links.length; index += 1) {
      if (from[index] < 0) continue;
      this.touching[this.ends[from[index]]++] = index;
      this.touching[this.ends[to[index]]++] = index;
    }
    // Drop repeats: both ends see a pair's links in the same order, so both
    // keep the first.
    const seenBy = new Int32Array(count).fill(-1);
    for (let slot = 0; slot < count; slot += 1) {
      let kept = this.starts[slot];
      for (let at = this.starts[slot]; at < this.ends[slot]; at += 1) {
        const index = this.touching[at];
        const other = from[index] === slot ? to[index] : from[index];
        if (seenBy[other] === slot) continue;
        seenBy[other] = slot;
        this.touching[kept++] = index;
      }
      this.ends[slot] = kept;
    }
  }

  /** The node's links, by the number `link` takes. */
  linksOf(node: string): Uint32Array {
    const slot = this.slots.get(node);
    return slot === undefined
      ? NO_LINKS
      : this.touching.subarray(this.starts[slot], this.ends[slot]);
  }

  link(index: number): E {
    const link = this.links[index];
    if (!link) throw new Error(`unknown graph link ${index}`);
    return link;
  }

  /** The nodes linked to this one. */
  neighbors(node: string): string[] {
    return Array.from(this.linksOf(node), (index) => {
      const { from, to } = this.links[index];
      return from === node ? to : from;
    });
  }
}
