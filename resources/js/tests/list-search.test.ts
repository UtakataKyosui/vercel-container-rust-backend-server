import { expect, it } from 'vite-plus/test';

import { searchMatcher } from '../lib/list-search';

it('matches all terms across fields, regardless of case and character width', () => {
    const matches = searchMatcher('  test　ｶﾀｶﾅ  ');

    expect(matches('Ｔｅｓｔ用', 'カタカナの説明')).toBe(true);
    expect(matches('テスト用', 'カタカナの説明')).toBe(false);
    expect(matches('Test用', null)).toBe(false);
});

it('keeps all records for whitespace and treats punctuation as literal text', () => {
    expect(searchMatcher('　 ')('未設定', null)).toBe(true);
    expect(searchMatcher('%')('100%')).toBe(true);
    expect(searchMatcher('%')('100件')).toBe(false);
});
