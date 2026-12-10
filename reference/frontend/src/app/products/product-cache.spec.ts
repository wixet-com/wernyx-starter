import '@angular/compiler';
import { TestBed } from '@angular/core/testing';
import { QueryClient } from '@tanstack/angular-query-experimental';
import { afterEach, describe, expect, it } from 'vitest';
import { injectProductsChanged } from './product-cache';

describe('products changed', () => {
  afterEach(() => TestBed.resetTestingModule());

  it('refreshes both listings (any page or user) and the account summary, and nothing else', async () => {
    const cache = new QueryClient();
    TestBed.configureTestingModule({ providers: [{ provide: QueryClient, useValue: cache }] });
    const keys = [
      ['/api/products', { limit: 20 }],
      ['/api/users/u1/products', { limit: 5 }],
      ['/api/me/summary'],
      ['/api/users', { limit: 20 }],
      ['/api/products/p1'],
    ];
    for (const key of keys) cache.setQueryData(key, {});
    await TestBed.runInInjectionContext(injectProductsChanged)();
    const invalidated = keys.map((key) => cache.getQueryState(key)?.isInvalidated);
    expect(invalidated).toEqual([true, true, true, false, false]);
  });
});
