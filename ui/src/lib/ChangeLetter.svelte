<script lang="ts">
  import type { ChangeKind } from './api';
  import { CHANGE_LETTER, changeLabel } from './detail';

  let { kind }: { kind: ChangeKind } = $props();
</script>

<span class="letter {kind}" title={changeLabel(kind)}>{CHANGE_LETTER[kind]}</span>

<style>
  .letter {
    flex: none;
    width: 14px;
    font-family: var(--font-mono);
    font-size: 11px;
    font-weight: 700;
    text-align: center;
  }
  .added {
    color: var(--added);
  }
  .modified {
    color: var(--modified);
  }
  .deleted {
    color: var(--danger);
  }
  .renamed,
  .copied {
    color: var(--accent);
  }
</style>
