import { LabelCount } from '../../core/desktop';

/** A line of the label tree: Gmail nests a label under another with a slash in its name. */
export interface LabelLine {
  /** The whole name, as Gmail knows it. */
  path: string;
  /** The last part of the name. */
  name: string;
  depth: number;
  /** Null for a parent that only exists in the names of its sublabels. */
  label: LabelCount | null;
}

const parts = (path: string) => path.split('/');

function compare(first: string, second: string): number {
  const [a, b] = [parts(first), parts(second)];
  for (let i = 0; i < Math.min(a.length, b.length); i++) {
    const order = a[i].localeCompare(b[i], undefined, { sensitivity: 'base' });
    if (order) return order;
  }
  return a.length - b.length;
}

export function labelTree(labels: readonly LabelCount[]): LabelLine[] {
  const byPath = new Map(labels.map((label) => [label.name.toLowerCase(), label]));
  const paths = new Map(labels.map((label) => [label.name.toLowerCase(), label.name]));
  for (const label of labels) {
    const names = parts(label.name);
    names.forEach((_, i) => {
      const path = names.slice(0, i + 1).join('/');
      if (!paths.has(path.toLowerCase())) paths.set(path.toLowerCase(), path);
    });
  }
  return [...paths.values()].sort(compare).map((path) => {
    const names = parts(path);
    return {
      path,
      name: names[names.length - 1],
      depth: names.length - 1,
      label: byPath.get(path.toLowerCase()) ?? null,
    };
  });
}
