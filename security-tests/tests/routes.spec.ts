import { readdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { expect, test } from '@playwright/test';

/**
 * E1: every route of the public `*_controller.rs` files is listed here, with the invariants that
 * test it, or why it needs none, or what is still owed. A new route fails this test until someone
 * decides which.
 */
type Coverage = { tested: string[] } | { publicByDesign: string } | { pending: string };

const coverage: Record<string, Coverage> = {
  'GET /api/v1/account/projects': { tested: ['A1', 'A6'] },
  'POST /api/v1/account/projects': { tested: ['A1', 'B3'] },
  'POST /api/v1/account/projects/batch': { pending: 'cross-account claim through the batch' },
  'POST /api/v1/account/projects/convert': { pending: 'A1, and refused without the project token and a membership (api test participant_tag)' },

  'POST /api/v1/auth/register': { tested: ['A5'] },
  'POST /api/v1/auth/login-salt': { publicByDesign: 'answers an unknown address like a known one (auth_controller.rs)' },
  'POST /api/v1/auth/login': { tested: ['A5', 'A6', 'C2', 'D1'] },
  'POST /api/v1/auth/verify-email/salt': { publicByDesign: 'the link holder owns the mailbox' },
  'POST /api/v1/auth/verify-email': { tested: ['A5'] },
  'POST /api/v1/auth/resend-verification': { pending: 'C1 rate limit, needs a stack behind prod nginx' },
  'POST /api/v1/auth/logout': { tested: ['A1'] },
  'DELETE /api/v1/auth/account': { tested: ['A7'] },
  'POST /api/v1/auth/account/delete': { tested: ['A6', 'A7'] },
  'PUT /api/v1/auth/preferences': { tested: ['A1'] },
  'PUT /api/v1/auth/payment-methods': { tested: ['A1'] },
  'PUT /api/v1/auth/keypair': { tested: ['A1'] },
  'PUT /api/v1/auth/keypair/wrap': { pending: 'A3: refused unless the public key is the stored one' },
  'GET /api/v1/auth/me': { tested: ['A1', 'A6'] },
  'PUT /api/v1/auth/kem-key': { pending: 'A1, and write-once: a second key is refused' },
  'PUT /api/v1/auth/identity-key': { tested: ['A1', 'A11'] },
  'PUT /api/v1/auth/password': { pending: 'refused without the current password proof; ends every other session' },
  'GET /api/v1/auth/rotation-set': { pending: 'A1: only the caller’s own escrow rows and labels' },
  'PUT /api/v1/auth/recovery-key': { pending: 'A1; a replacement waits 72 hours' },
  'POST /api/v1/auth/recovery-key/cancel': { pending: 'refused without the current recovery key' },
  'POST /api/v1/auth/forgot-password': { pending: 'C1 rate limit; same answer for an unknown address' },
  'POST /api/v1/auth/recovery/start': { pending: 'refused without a live reset link' },
  'POST /api/v1/auth/recovery/wrap': { pending: 'refused without both the link and the recovery auth secret' },
  'POST /api/v1/auth/recovery/complete': { pending: 'refused without both the link and the recovery auth secret' },
  'POST /api/v1/auth/reset/request': { pending: 'refused without a live reset link; in effect only 72 hours later' },
  'POST /api/v1/auth/reset/cancel': { pending: 'refused without the password proof or the recovery auth secret' },
  'POST /api/v1/auth/retired': { pending: 'refused without the replaced password’s proof' },
  'POST /api/v1/auth/reset/undo': { pending: 'refused without the replaced password’s proof' },

  'POST /api/v1/expenses': { tested: ['B6', 'D1'] },
  'POST /api/v1/expenses/batch': { tested: ['C3'] },
  'PUT /api/v1/expenses': { tested: ['B2'] },
  'GET /api/v1/projects/{project_id}/expenses': { tested: ['C3'] },
  'GET /api/v1/projects/{project_id}/expenses/{expense_id}': { tested: ['B2', 'B5'] },
  'POST /api/v1/expenses/delete': { tested: ['B2'] },

  'POST /api/v1/friends/requests': { tested: ['A1', 'A2'] },
  'POST /api/v1/friends/requests/from-project': { pending: 'A2 through a project participant' },
  'GET /api/v1/friends': { tested: ['A1', 'A2', 'A11'] },
  'GET /api/v1/friends/in-project/{project_id}': { tested: ['A1'] },
  'POST /api/v1/friends/requests/{id}/accept': { tested: ['A1', 'A2'] },
  'DELETE /api/v1/friends/requests/{id}': { tested: ['A1', 'A2'] },
  'DELETE /api/v1/friends/{id}': { tested: ['A1'] },
  'PUT /api/v1/friends/pins': { tested: ['A1'] },
  'POST /api/v1/friends/requests/keys': { tested: ['A1', 'A2'] },
  'PUT /api/v1/friends/requests/names': { tested: ['A1', 'A2'] },
  'POST /api/v1/friends/requests/stock': { tested: ['A1'] },
  'PUT /api/v1/friends/names': { tested: ['A1', 'A2'] },
  'POST /api/v1/friends/in-projects': { tested: ['A1'] },
  'PUT /api/v1/auth/display-name': { tested: ['A1'] },
  'POST /api/v1/mail/unsubscribe': { tested: ['A9'] },

  'GET /api/v1/distinctions/keys': { publicByDesign: 'the public verification keys, same answer for everyone' },
  'POST /api/v1/distinctions/sign': { tested: ['A1'] },
  'PUT /api/v1/distinctions': { tested: ['A1'] },

  'POST /api/v1/projects/{project_id}/invitations': { tested: ['A8'] },
  'POST /api/v1/projects/{project_id}/invitations/batch': { tested: ['A8'] },
  'GET /api/v1/projects/invitations': { tested: ['A1', 'A8'] },
  'GET /api/v1/projects/{project_id}/invitations/sent': { tested: ['A1'] },
  'DELETE /api/v1/projects/invitations/{id}': { tested: ['A1'] },

  'GET /api/v1/fx/rates': { publicByDesign: 'public exchange rates, same answer for everyone' },
  'GET /api/v1/fx/months': { publicByDesign: 'every month of public exchange rates, no parameter, same answer for everyone' },
  'GET /api/v1/projects/{project_id}/history': { tested: ['B2', 'B5'] },

  'GET /api/v1/projects/{project_id}/expenses/{expense_id}/payments': { tested: ['B2'] },
  'GET /api/v1/projects/{project_id}/payments': { tested: ['B2', 'B5'] },
  'GET /api/v1/projects/{project_id}/sync/{known_version}': { tested: ['B5'] },
  'POST /api/v1/projects/sync': { pending: 'B5 on the batched sync' },

  'GET /api/v1/projects/{project_id}': { tested: ['B5'] },
  'POST /api/v1/projects/batch': { pending: 'B5 on the batched read' },
  'POST /api/v1/projects': { tested: ['B7', 'C3', 'D1'] },
  'PUT /api/v1/projects': { pending: 'B4: refused on a read-only or demo project' },
  'POST /api/v1/projects/convert': { tested: ['B3'] },
  'POST /api/v1/projects/members': { publicByDesign: 'anonymous membership, idempotent (projects_controller.rs)' },
  'POST /api/v1/projects/leave': { publicByDesign: 'anonymous leave; teardown is the sweep, never inline (projects_controller.rs)' },
  'POST /api/v1/projects/admins': { pending: 'admin only; the target is an account member of the same project' },
  'POST /api/v1/projects/admins/revoke': { pending: 'admin only' },
  'POST /api/v1/projects/admins/step-down': { pending: 'only the caller’s own role' },
  'POST /api/v1/projects/creator/claim': { pending: 'refused without the creator secret or once the project has an admin' },

  'POST /api/v1/projects/rotation': { tested: ['B8'] },
  'POST /api/v1/projects/rotation/rows': { tested: ['B8'] },
  'PUT /api/v1/projects/rotation/rows': { pending: 'admin only is B8; rows of that project only is owed' },
  'POST /api/v1/projects/rotation/members': { tested: ['B8'] },
  'POST /api/v1/projects/rotation/commit': { tested: ['B8'] },
  'POST /api/v1/projects/rotation/abort': { tested: ['B8'] },
  'GET /api/v1/account/rotation-boxes': { pending: 'A1: only boxes addressed to the caller' },
  'POST /api/v1/account/rotation-boxes/done': { pending: 'only the caller’s own box' },
  'PUT /api/v1/account/projects/member-key': { pending: 'A1: only for a project the caller is a member of' },
  'PUT /api/v1/account/projects/member-keys': { pending: 'A1: only into the caller’s own memberships, each under a token that opens the project (api test member_keys_batch)' },

  'PUT /api/v1/push/token': { pending: 'A4: a token registers for the caller only' },
  'POST /api/v1/push/unregister': { pending: 'A4' },
  'POST /api/v1/push/verify': { pending: 'A4' },

  'POST /api/v1/recurring': { tested: ['B2'] },
  'PUT /api/v1/recurring': { tested: ['B2'] },
  'POST /api/v1/recurring/delete': { tested: ['B2'] },
  'POST /api/v1/recurring/materialize': { tested: ['B2'] },

  'POST /api/v1/reminders': { tested: ['A1'] },
  'GET /api/v1/reminders': { tested: ['A1'] },
  'POST /api/v1/reminders/seen': { tested: ['A1'] },
  'POST /api/v1/reminders/handle': { pending: '14.17: project token, live anonymous member, Android endpoint proved (api tests reminder_handles)' },
  'PUT /api/v1/reminders/handle/slot': { pending: '14.17: project token, live anonymous member (api tests reminder_handles)' },
  'POST /api/v1/reminders/handle/slot/delete': { pending: '14.17: only with the row secret (api tests reminder_handles)' },
  'POST /api/v1/reminders/slots': { pending: '14.17: project token (api tests reminder_handles)' },
  'POST /api/v1/reminders/by-tag': { pending: '14.17: project token (api tests reminder_handles)' },
  'POST /api/v1/reminders/by-tag/seen': { pending: '14.17: project token (api tests reminder_handles)' },
  'POST /api/v1/requests/ack': { publicByDesign: 'deletes only the outcome kept under the random UUID v4 its sender drew, same empty answer for any id (docs/auth.md)' },

  'POST /api/v1/fetch/tricount': { pending: 'D2: only the Tricount host is ever called' },

  'DELETE /api/v1/projects/{project_id}/users/{user_id}': { tested: ['B2'] },
  'PUT /api/v1/users': { tested: ['B2'] },
  'PUT /api/v1/users/batch': { tested: ['B2'] },
  'POST /api/v1/users': { tested: ['B2'] },
  'GET /api/v1/projects/{project_id}/users': { tested: ['B2', 'B5'] },
};

function controllerFiles(dir: string): string[] {
  return readdirSync(dir, { withFileTypes: true }).flatMap((entry) => {
    const path = join(dir, entry.name);
    if (entry.isDirectory()) return entry.name === 'server' ? [] : controllerFiles(path);
    return entry.name.endsWith('_controller.rs') ? [path] : [];
  });
}

function publicRoutes(): string[] {
  const routes = controllerFiles(join(__dirname, '..', '..', 'packages', 'api', 'src')).flatMap((file) =>
    [...readFileSync(file, 'utf8').matchAll(/#\[(get|post|put|delete|patch)\("([^"]+)"\)\]/g)].map(
      ([, method, path]) => `${method.toUpperCase()} ${path.split('?')[0]}`,
    ),
  );
  return routes.sort();
}

test('E1 every public route is tested, public by design, or listed as owed', () => {
  const routes = publicRoutes();
  expect(routes.length).toBeGreaterThan(0);
  expect(routes, 'routes in the controllers vs routes listed here').toEqual(Object.keys(coverage).sort());

  const pending = Object.entries(coverage).filter(([, c]) => 'pending' in c);
  test.info().annotations.push({
    type: 'coverage',
    description: `${routes.length - pending.length} of ${routes.length} routes tested or public by design; ${pending.length} owed: ${pending.map(([r]) => r).join(', ')}`,
  });
});
