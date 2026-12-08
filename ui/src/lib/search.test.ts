import { describe, expect, it } from 'vitest';
import { counter, marks, needle, shaMark, stepStart } from './search';

// The same cases as the tests of `crates/delfos-core/src/search.rs`, where the search itself runs.
describe('marks', () => {
  const marked = (text: string, query: string) =>
    marks(text, needle(query))
      .filter((p) => p.mark)
      .map((p) => p.text);

  it('marks every occurrence, ignoring case', () => {
    expect(marks('Fix the search box', 'search')).toEqual([
      { text: 'Fix the ', mark: false },
      { text: 'search', mark: true },
      { text: ' box', mark: false },
    ]);
    expect(marked("Merge branch 'feature/SEARCH'", 'search')).toEqual(['SEARCH']);
    expect(marked('Ana and ANA', 'ana')).toEqual(['Ana', 'ANA']);
  });

  it('marks text that is not ASCII, ignoring case', () => {
    expect(marked('Añade la búsqueda', 'BÚSQUEDA')).toEqual(['búsqueda']);
    expect(marked('Ñandú Pérez', 'ñandú')).toEqual(['Ñandú']);
    expect(marked('Ñandú Pérez', 'perez')).toEqual([]);
  });

  it('ignores the spaces around the query', () => {
    expect(marked('Initial commit', '  initial commit ')).toEqual(['Initial commit']);
  });

  it('keeps the text whole when there is nothing to mark', () => {
    expect(marks('Initial commit', '')).toEqual([{ text: 'Initial commit', mark: false }]);
    expect(marks('Initial commit', 'zzz')).toEqual([{ text: 'Initial commit', mark: false }]);
    expect(marks('', 'a')).toEqual([{ text: '', mark: false }]);
  });

  it('marks the whole text and occurrences next to each other', () => {
    expect(marks('aa', 'a')).toEqual([
      { text: 'a', mark: true },
      { text: 'a', mark: true },
    ]);
    expect(marks('Fix', 'fix')).toEqual([{ text: 'Fix', mark: true }]);
  });

  it('marks nothing when lowercase changes the length of the text', () => {
    expect(marks('İstanbul', 'stan')).toEqual([{ text: 'İstanbul', mark: false }]);
  });
});

describe('shaMark', () => {
  it('matches the start of the SHA from four digits', () => {
    expect(shaMark('b2c3d4e5f6', needle('B2C3'))).toBe(4);
    expect(shaMark('a1b2c3d4e5', 'b2c3')).toBe(0);
    expect(shaMark('b2c3d4e5f6', 'b2c')).toBe(0);
    expect(shaMark('d4e5f6a1b2', 'd4e5f6a1b2')).toBe(10);
    expect(shaMark('d4e5f6a1b2', 'd4e5 ')).toBe(0);
  });
});

describe('stepStart', () => {
  it('starts after the selection going down and before it going up, around the ends', () => {
    expect(stepStart(3, 10, true)).toBe(4);
    expect(stepStart(9, 10, true)).toBe(0);
    expect(stepStart(3, 10, false)).toBe(2);
    expect(stepStart(0, 10, false)).toBe(9);
  });

  it('starts from the first row going down and the last going up without a selection', () => {
    expect(stepStart(null, 10, true)).toBe(0);
    expect(stepStart(null, 10, false)).toBe(9);
  });
});

describe('counter', () => {
  it('says which result is selected, how many there are, or that there are none', () => {
    expect(counter({ total: 1234, hit: { row: 50, index: 2 } }, 50)).toBe('3 de 1234');
    expect(counter({ total: 12345, hit: { row: 50, index: 2 } }, 7)).toBe('12.345 resultados');
    expect(counter({ total: 1, hit: { row: 50, index: 0 } }, null)).toBe('1 resultado');
    expect(counter({ total: 0, hit: null }, null)).toBe('Sin resultados');
  });
});
