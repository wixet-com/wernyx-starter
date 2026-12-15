import type { Routes } from '@angular/router';
import { authGuard, guestGuard } from '@wernyx/auth';

/*
 * Guards only decide which screen is shown; the API protects the data (token on every request).
 * Each page is its own chunk: only the visited one is downloaded.
 */
export const routes: Routes = [
  {
    path: 'login',
    canMatch: [guestGuard('/products')],
    loadComponent: () => import('./login').then((m) => m.LoginPage),
  },
  {
    path: '',
    canMatch: [authGuard()],
    loadComponent: () => import('./shell').then((m) => m.Shell),
    children: [
      { path: '', pathMatch: 'full', redirectTo: 'products' },
      {
        path: 'products',
        loadComponent: () => import('./products/products-page').then((m) => m.ProductsPage),
      },
      {
        path: 'products/:id',
        loadComponent: () => import('./products/product-page').then((m) => m.ProductPage),
      },
      {
        path: 'variants/:id',
        loadComponent: () => import('./products/variant-page').then((m) => m.VariantPage),
      },
      { path: 'users', loadComponent: () => import('./users/users-page').then((m) => m.UsersPage) },
      {
        path: 'users/:id',
        loadComponent: () => import('./users/user-page').then((m) => m.UserPage),
      },
      {
        path: 'account',
        loadComponent: () => import('./account/account-page').then((m) => m.AccountPage),
      },
      { path: 'mcp', loadComponent: () => import('./mcp/mcp-page').then((m) => m.McpPage) },
      { path: '**', loadComponent: () => import('./not-found').then((m) => m.NotFoundPage) },
    ],
  },
];
