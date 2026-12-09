import { describe, expect, it } from 'vitest';
import * as model from '../api/model';
import { APP_EN, APP_ES } from './messages';

/** Every error code the contract declares, from the enums orval generates (`ApiErrorResponseXCode`). */
const contractCodes = [
  ...new Set(
    Object.entries(model)
      .filter(
        ([name, value]) =>
          /^ApiErrorResponse\w*Code$/.test(name) && typeof value === 'object' && value !== null,
      )
      .flatMap(([, value]) => Object.values<string>(value)),
  ),
].sort();

describe('error texts', () => {
  it('reads the error codes of the contract', () => {
    expect(contractCodes).toContain('user_in_use');
    expect(contractCodes).toContain('validation_error');
  });

  it.each([
    ['en', APP_EN],
    ['es', APP_ES],
  ])('every error code of the contract has a text in %s', (_, messages) => {
    const missing = contractCodes.filter((code) => !Object.hasOwn(messages.api.errors, code));
    expect(missing).toEqual([]);
  });
});
