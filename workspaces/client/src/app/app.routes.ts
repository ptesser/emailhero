import { Routes } from '@angular/router';

export const routes: Routes = [
  {
    path: '',
    loadComponent: () => import('./shell/shell').then((m) => m.Shell),
    children: [
      { path: '', pathMatch: 'full', redirectTo: 'dashboard' },
      {
        path: 'messages',
        loadComponent: () =>
          import('./messages/messages-page/messages-page').then((m) => m.MessagesPage),
      },
      {
        path: 'dashboard',
        loadComponent: () =>
          import('./dashboard/dashboard-page/dashboard-page').then((m) => m.DashboardPage),
      },
      {
        path: 'semantic',
        loadComponent: () =>
          import('./semantic/semantic-page/semantic-page').then((m) => m.SemanticPage),
      },
      {
        path: 'tags',
        loadComponent: () => import('./tags/tags-page/tags-page').then((m) => m.TagsPage),
      },
      {
        path: 'accounts',
        loadComponent: () =>
          import('./accounts/accounts-page/accounts-page').then((m) => m.AccountsPage),
      },
      {
        path: 'status',
        loadComponent: () => import('./status/status-page/status-page').then((m) => m.StatusPage),
      },
    ],
  },
  { path: '**', redirectTo: '' },
];
