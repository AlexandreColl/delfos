import { describe, expect, it } from 'vitest';
import type { RefLabel } from './api';
import { groupBadges } from './badges';

const ref = (name: string, kind: RefLabel['kind'], current = false): RefLabel => ({ name, kind, current });

describe('groupBadges', () => {
  it('merges a local branch with its remote counterpart', () => {
    const badges = groupBadges([ref('main', 'local', true), ref('origin/main', 'remote')]);
    expect(badges).toEqual([{ name: 'main', local: true, remote: true, tag: false, current: true }]);
  });

  it('keeps remotes without a local branch and tags as their own badges', () => {
    const badges = groupBadges([ref('v1.0.0', 'tag'), ref('origin/feature/x', 'remote'), ref('main', 'local')]);
    expect(badges.map((b) => b.name)).toEqual(['main', 'origin/feature/x', 'v1.0.0']);
    expect(badges[1]).toMatchObject({ local: false, remote: true });
    expect(badges[2]).toMatchObject({ tag: true });
  });

  it('matches remote names with slashes on the part after the remote', () => {
    const badges = groupBadges([ref('feature/a', 'local'), ref('upstream/feature/a', 'remote')]);
    expect(badges).toHaveLength(1);
    expect(badges[0].remote).toBe(true);
  });

  it('returns nothing for a commit without references', () => {
    expect(groupBadges([])).toEqual([]);
  });
});
