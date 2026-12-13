import { listContract } from '@wernyx/api';
import { describe, expect, it } from 'vitest';
import { listProductsQuery } from '../../api/list-queries';

/*
 * The listing contract comes from the generated description. If the API changes sort, limits or filters,
 * this test (and the page at startup) says so before the table requests something the API rejects.
 */
describe('products listing contract', () => {
  it('matches what the page expects from the API', () => {
    const contract = listContract(listProductsQuery, { filters: { name: 'contains' } });
    expect(contract).toMatchObject({
      sortKeys: ['id', 'name'],
      defaultSort: 'id',
      defaultDirection: 'desc',
      defaultLimit: 20,
      maxLimit: 100,
    });
  });
});
