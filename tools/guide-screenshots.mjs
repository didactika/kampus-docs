// ------------------------------------------------------------------------------
//
//     _  __    _    __  __ ____  _   _ ____
//    | |/ /   / \  |  \/  |  _ \| | | / ___|
//    | ' /   / _ \ | |\/| | |_) | | | \___ \
//    | . \  / ___ \| |  | |  __/| |_| |___) |
//    |_|\_\/_/   \_\_|  |_|_|    \___/|____/
//
//    Knowledge Academic Modular Platform for Universal Study
//
// ------------------------------------------------------------------------------
//
// This file is part of Kampus - https://github.com/didactika/kampus
//
// Kampus is free software: you can redistribute it and/or modify it under the terms of the
// GNU Affero General Public License as published by the Free Software Foundation, either
// version 3 of the License, or (at your option) any later version.
//
// Kampus is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without
// even the implied warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License along with Kampus.
// If not, see <https://www.gnu.org/licenses/>.
//
// @package   kampus-docs
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

/**
 * Takes the screenshots of the guides for people, in English and in Spanish, against a running Kampus: it makes invented
 * people with their own accounts, fills one course, photographs the screens at 1280 px and takes everything it made
 * away again, also when it fails; what a run that was cut short left is taken away by the next one. The account it signs
 * in with only makes and removes that; its home, its profile and its language are never touched. Forms that would leave
 * something behind, such as a published policy, are photographed filled in and never sent.
 *
 * Usage: node tools/guide-screenshots.mjs [language] [name...]
 *
 * It needs Playwright and sharp, taken from the packages of the checkout of Kampus it runs in (`KAMPUS_REPO_DIR`), and
 * `KAMPUS_E2E_URL`, `KAMPUS_E2E_USER` and `KAMPUS_E2E_PASSWORD`, as the end-to-end tests of Kampus. `KAMPUS_GUIDES_COURSE`
 * is the short name of the course to fill: one nobody uses, since everything in it is taken away. `KAMPUS_E2E_API` is the
 * address of the API when it is reached without the client.
 */
import fs from 'node:fs';
import { createRequire } from 'node:module';
import path from 'node:path';

const { env } = process;
const from = createRequire(path.resolve(env.KAMPUS_REPO_DIR ?? '../kampus', 'package.json'));
const { chromium, request } = from('playwright');
const sharp = from('sharp');

const base = env.KAMPUS_E2E_URL ?? 'http://localhost:3000';
const api = env.KAMPUS_E2E_API ?? `${base}/api/v1`;
const code = env.KAMPUS_GUIDES_COURSE ?? 'HUM122';
/** The names and the dates the course had, kept until they are given back. */
const journal = path.resolve(import.meta.dirname, '../.guide-screenshots.json');
const output = path.resolve(import.meta.dirname, '../src/assets/guides');
const [only, ...names] = process.argv.slice(2);
const PASSWORD = `guides-${crypto.randomUUID()}`;

/** The words of what is made for the screenshots, by language. */
const WORDS = {
  en: {
    course: ['Philosophy of Science', 'How science works, what makes a good explanation and why theories change.'],
    sections: ['What is science?', 'Explanations and laws'],
    modules: [
      ['Welcome and syllabus', 'Reading: the problem of induction', 'Reading: science and method'],
      ['Reading: what explains a fact', 'Case study: the ether'],
    ],
    ways: ['Enrolled by the faculty', 'With the key of the class', 'Guest students'],
    groups: ['Group A', 'Group B'],
    records: ['Essay', 'Oral exam', 'Participation'],
    scale: ['Achievement', ['Not yet', 'Fair', 'Good', 'Excellent']],
    letters: [['A', 90], ['B', 75], ['C', 60], ['D', 50], ['F', 0]],
    message: 'I study Physics and would like to follow the course this term.',
    deletion: 'I have finished my studies and no longer use the campus.',
    policy: ['Terms of use', 'You use your account yourself and do not share its password.', 'What you write on the campus is respectful of others.'],
    token: 'Timetable of the department',
    dates: ['Oral exam', 'Visit to the observatory'],
    assignment: {
      title: 'Commentary: a law of nature',
      about: '<p>Choose a law of nature and explain, in <strong>one page</strong>, what makes it a law and not only something that has always happened.</p><ul><li>Give an example and one that is not.</li><li>Name what you have read.</li></ul>',
      text: '<p>That every coin in my pocket is made of copper may be true, and nobody would call it a law. That copper leads electricity is one, and the difference is not how many times we have seen it.</p><p>A law tells us also <strong>what would happen</strong>: if this coin were of copper, it would lead electricity. Nothing I know of my pocket says what another coin would be made of if I put it there.</p>',
      file: ['Readings.txt', 'What I have read\n\n1. The handbook of the course, unit 2.\n2. My notes of the visit to the laboratory.\n'],
      feedback: '<p>You go to the point, and the example of the coins explains it well. In the next one, answer also who thinks otherwise.</p>',
    },
  },
  es: {
    course: ['Filosofía de la ciencia', 'Cómo funciona la ciencia, qué hace buena una explicación y por qué cambian las teorías.'],
    sections: ['¿Qué es la ciencia?', 'Explicaciones y leyes'],
    modules: [
      ['Bienvenida y programa', 'Lectura: el problema de la inducción', 'Lectura: ciencia y método'],
      ['Lectura: qué explica un hecho', 'Caso de estudio: el éter'],
    ],
    ways: ['Matriculados por la facultad', 'Con la clave de la clase', 'Estudiantes invitados'],
    groups: ['Grupo A', 'Grupo B'],
    records: ['Ensayo', 'Examen oral', 'Participación'],
    scale: ['Logro', ['Por lograr', 'Suficiente', 'Bien', 'Excelente']],
    letters: [['A', 90], ['B', 75], ['C', 60], ['D', 50], ['F', 0]],
    message: 'Estudio Física y me gustaría seguir el curso este trimestre.',
    deletion: 'He terminado mis estudios y ya no uso el campus.',
    policy: ['Términos de uso', 'Usas tu cuenta en persona y no compartes su contraseña.', 'Lo que escribes en el campus respeta a los demás.'],
    token: 'Horario del departamento',
    dates: ['Examen oral', 'Visita al observatorio'],
    assignment: {
      title: 'Comentario: una ley de la naturaleza',
      about: '<p>Elige una ley de la naturaleza y explica, en <strong>una página</strong>, qué la hace una ley y no solo algo que siempre ha ocurrido.</p><ul><li>Da un ejemplo y otro que no lo sea.</li><li>Cita lo que has leído.</li></ul>',
      text: '<p>Que todas las monedas de mi bolsillo sean de cobre puede ser cierto, y nadie lo llamaría una ley. Que el cobre conduce la electricidad sí lo es, y la diferencia no está en cuántas veces lo hemos visto.</p><p>Una ley dice también <strong>qué ocurriría</strong>: si esta moneda fuera de cobre, conduciría la electricidad. Nada de lo que sé de mi bolsillo dice de qué sería otra moneda si la metiera en él.</p>',
      file: ['Lecturas.txt', 'Lo que he leído\n\n1. El manual del curso, unidad 2.\n2. Mis notas de la visita al laboratorio.\n'],
      feedback: '<p>Vas al grano, y el ejemplo de las monedas lo explica bien. En el siguiente, responde también a quien piensa lo contrario.</p>',
    },
  },
};

/** The invented people: the one who administers, the one who teaches and those who learn. */
const PEOPLE = [
  ['manager', 'Marta', 'Serra'],
  ['teacher', 'Elena', 'Vidal'],
  ['nora', 'Nora', 'Lind'],
  ['tomas', 'Tomás', 'Rey'],
  ['iris', 'Iris', 'Fontana'],
  ['omar', 'Omar', 'Haddad'],
];

/** The texts of the client, of its reports and of its assignments in a language, by key. */
const textsOf = (language) =>
  Object.assign(
    {},
    ...[`web/src/i18n/strings/${language}.json`, `crates/reports/web/strings/${language}.json`, `crates/activity/plugins/assignment/web/strings/${language}.json`].map((file) =>
      JSON.parse(fs.readFileSync(path.resolve(env.KAMPUS_REPO_DIR ?? '../kampus', file), 'utf8')),
    ),
  );

/** The API as somebody signed in; an answer that is not good stops the run unless `loose`, and one that restarts is waited for. */
async function signIn(name, password) {
  const context = await request.newContext({ extraHTTPHeaders: { 'X-Kampus': '1', Accept: 'application/json' } });
  const send = async (method, address, options, tries = 20) => {
    try {
      return await context.fetch(`${api}${address}`, { method, ...options });
    } catch (failure) {
      if (!tries || !/ECONNREFUSED|EAI_AGAIN/.test(failure.message)) throw new Error(`${method} ${address}: ${failure.message}`);
      await new Promise((resolve) => setTimeout(resolve, 3000));
      return send(method, address, options, tries - 1);
    }
  };
  const call = async (method, address, data, { version, loose = false } = {}) => {
    const answer = await send(method, address, { data, headers: version === undefined ? {} : { 'If-Match': `"${version}"` } });
    const text = await answer.text();
    if (!answer.ok() && !loose) throw new Error(`${method} ${address}: ${answer.status()} ${text.slice(0, 400)}`);
    return answer.ok() && text ? JSON.parse(text) : null;
  };
  await call('POST', '/identity/auth/sign-in', { name, password });
  /** Deletes something at the version it has now; nothing when it is no longer there. */
  const remove = async (address) => {
    const known = await call('GET', address, undefined, { loose: true });
    if (known) await call('DELETE', address, undefined, { version: known.version });
  };
  /** The session as the browser keeps it for the client. */
  const state = async () => {
    const { cookies } = await context.storageState();
    return { cookies: cookies.map((cookie) => ({ ...cookie, domain: new URL(base).hostname, secure: base.startsWith('https:') })), origins: [] };
  };
  return { call, remove, state };
}

/** The username of an invented person. */
const usernameOf = (given, family) => `${given}.${family}`.normalize('NFD').replace(/[^\w.]/g, '').toLowerCase();

/** The course to fill. */
async function courseToFill(admin, campus) {
  const { items } = await admin.call('GET', `/courses/campuses/${campus}/catalogue?q=${encodeURIComponent(code)}`);
  const id = items.find((one) => one.short_name === code)?.id;
  if (!id) throw new Error(`there is no course ${code}`);
  return admin.call('GET', `/courses/courses/${id}`);
}

/** The moment some days from now, on the hour. */
const inDays = (days, hour = 10) => {
  const moment = new Date(Date.now() + days * 86_400_000);
  moment.setUTCHours(hour, 0, 0, 0);
  return moment.toISOString();
};

/** Takes away the invented people, whose data is erased, and everything the course holds, and gives it its names and dates back. */
async function takeAway(admin, campus) {
  const usernames = PEOPLE.map(([, given, family]) => usernameOf(given, family));
  const invented = async () => (await admin.call('GET', `/identity/campuses/${campus}/accounts?q=example.org&limit=100`)).items.filter((one) => usernames.includes(one.username) && one.email === `${one.username}@example.org`);
  for (const { id } of await invented()) {
    await admin.call('POST', '/privacy/requests', { account: id, kind: 'deletion', reason: 'Made for the screenshots of the guides.' }, { loose: true });
    const { items } = await admin.call('GET', `/privacy/campuses/${campus}/requests?kind=deletion&state=awaiting_approval&limit=100`);
    for (const one of items.filter((asked) => asked.account === id)) await admin.call('POST', `/privacy/requests/${one.id}/decision`, { approve: true });
  }
  // Their data is erased in the background.
  for (let tries = 40; (await invented()).length; tries -= 1) {
    if (!tries) throw new Error('the invented people are still there');
    await new Promise((resolve) => setTimeout(resolve, 3000));
  }

  const course = await courseToFill(admin, campus);
  const { id, scope } = course;
  await admin.call('PUT', `/progress/courses/${id}/criteria`, { criteria: [] });
  for (const way of await admin.call('GET', `/enrol/courses/${id}/enrolment-instances`)) await admin.remove(`/enrol/enrolment-instances/${way.id}`);
  for (const group of await admin.call('GET', `/courses/courses/${id}/groups`)) await admin.remove(`/courses/groups/${group.id}`);
  const { records } = await admin.call('GET', `/records/courses/${id}/records`);
  for (const record of records.filter((one) => one.kind === 'manual')) await admin.remove(`/records/records/${record.id}`);
  for (const scale of await admin.call('GET', `/records/scopes/${scope}/scales`)) if (scale.scope === scope) await admin.call('DELETE', `/records/scopes/${scope}/scales/${encodeURIComponent(scale.code)}`);
  await admin.call('DELETE', `/records/scopes/${scope}/letters`, undefined, { loose: true });
  const dates = await admin.call('GET', `/calendar/courses/${id}/calendar?from=${inDays(-1)}&to=${inDays(30)}`);
  for (const { entry } of dates.filter((one) => one.entry && one.scope === scope)) await admin.remove(`/calendar/entries/${entry}`);
  const sections = await admin.call('GET', `/courses/courses/${id}/sections`);
  for (const [at, section] of sections.entries()) {
    for (const module of await admin.call('GET', `/activities/sections/${section.id}/course-modules`)) {
      await admin.remove(`/activities/course-modules/${module.id}`);
      await admin.call('DELETE', `/activities/course-modules/${module.id}/bin`);
    }
    if (at) await admin.remove(`/courses/sections/${section.id}`);
    else if (section.title) await admin.call('PUT', `/courses/sections/${section.id}`, { title: null, summary: null, visibility: section.visibility }, { version: section.version });
  }
  if (fs.existsSync(journal)) {
    await rename(admin, course, ...JSON.parse(fs.readFileSync(journal, 'utf8')));
    fs.rmSync(journal);
  }
}

/** Gives a course a name, a summary and dates, and leaves the rest as it is. */
function rename(admin, { id, version, short_name, code, layout, visibility, language_code }, full_name, summary, starts_at, ends_at) {
  return admin.call('PUT', `/courses/courses/${id}`, { short_name, code, layout, starts_at, ends_at, visibility, language_code, full_name, summary }, { version });
}

/** Makes the people of the screenshots, each with a session of their own. */
async function makePeople(admin, campus) {
  const people = {};
  for (const [key, given, family] of PEOPLE) {
    const username = usernameOf(given, family);
    const { id } = await admin.call('POST', `/identity/campuses/${campus}/accounts`, { email: `${username}@example.org`, username, password: PASSWORD });
    const profile = await admin.call('GET', `/users/accounts/${id}/profile`, undefined, { loose: true });
    await admin.call('PUT', `/users/accounts/${id}/profile`, { given_name: given, family_name: family, display_name: `${given} ${family}` }, { version: profile?.version ?? 0 });
    people[key] = { id, ...(await signIn(username, PASSWORD)) };
  }
  return people;
}

/** Fills the course, which is in progress: its names, dates, sections, pages, ways in, groups, grades and progress. */
async function fillCourse(admin, campus, people, words) {
  const known = await courseToFill(admin, campus);
  const { id } = known;
  fs.writeFileSync(journal, JSON.stringify([known.full_name, known.summary, known.starts_at, known.ends_at]));
  await rename(admin, known, ...words.course, inDays(-60, 0), inDays(60, 0));
  for (const [at, title] of words.dates.entries()) await admin.call('POST', '/calendar/entries', { scope: known.scope, title, starts_at: inDays(5 + 7 * at), ends_at: inDays(5 + 7 * at, 12) });

  const [first] = await admin.call('GET', `/courses/courses/${id}/sections`);
  await admin.call('PUT', `/courses/sections/${first.id}`, { title: words.sections[0], summary: null, visibility: first.visibility }, { version: first.version });
  const second = await admin.call('POST', `/courses/courses/${id}/sections`, { title: words.sections[1] });
  const modules = [];
  for (const [at, section] of [first.id, second.id].entries()) {
    for (const title of words.modules[at]) {
      const module = await admin.call('POST', `/activities/sections/${section}/course-modules`, { type: 'activities.page', title, settings: { content: `<p>${title}</p>` } });
      modules.push(module);
      await admin.call('PUT', `/progress/course-modules/${module.id}/rules`, { kinds: ['manual'] });
    }
  }

  const roles = await admin.call('GET', `/access/scopes/${campus}/roles`);
  const role = (name) => roles.find((one) => one.short_name === name).id;
  const way = (settings) => admin.call('POST', `/enrol/courses/${id}/enrolment-instances`, settings);
  const learners = [people.nora, people.tomas, people.iris];
  await admin.call('POST', `/access/scopes/${known.scope}/grants`, { principal: people.teacher.id, role: role('teacher') });
  const byHand = await way({ method: 'manual', name: words.ways[0], role: role('learner') });
  await admin.call('POST', `/enrol/enrolment-instances/${byHand.id}/enrolments`, { accounts: learners.map((one) => one.id) });
  await way({ method: 'self', name: words.ways[1], role: role('learner'), key: 'induction', capacity: 40 });
  const asking = await way({ method: 'self', name: words.ways[2], role: role('learner'), requires_approval: true, default_days: 120 });

  for (const [at, name] of words.groups.entries()) {
    const group = await admin.call('POST', `/courses/courses/${id}/groups`, { name });
    for (const learner of learners.filter((_, i) => i % 2 === at)) await admin.call('POST', `/courses/groups/${group.id}/members`, { account: learner.id });
  }

  for (const [learner, done] of [[people.nora, 4], [people.tomas, 2], [people.iris, 1]]) for (const module of modules.slice(0, done)) await learner.call('PUT', `/progress/course-modules/${module.id}/mark`);
  await admin.call('PUT', `/progress/courses/${id}/criteria`, { aggregation: 'all', criteria: modules.slice(0, 2).map((module) => ({ kind: 'activity', module: module.id, required: 'done' })) });
  return { id, scope: known.scope, asking: asking.id };
}

/** Sets how the course grades: a scale, letters, records and the grades of who learns in it. */
async function grade(admin, course, people, words) {
  const [name, items] = words.scale;
  const scale = await admin.call('POST', `/records/scopes/${course.scope}/scales`, { name, items });
  await admin.call('POST', `/records/scopes/${course.scope}/letters`, { bands: words.letters.map(([letter, from]) => ({ letter, min_percent: String(from) })) });
  const marks = [['8.5', '7', '9'], ['7.5', '6', '8'], ['3', '2', '4']];
  for (const [at, title] of words.records.entries()) {
    const graded = at === 2 ? { grade_type: 'scale', scale: scale.id } : { min: '0', max: '10', pass_grade: '5' };
    const record = await admin.call('POST', `/records/courses/${course.id}/records/items`, { title, ...graded });
    await admin.call('PUT', `/records/records/${record.id}/grades`, { source: 'teacher', grades: [people.nora, people.tomas, people.iris].map((one, i) => ({ account: one.id, raw: marks[at][i] })) });
  }
}

/** Asks for a piece of work: one learner is preparing it, another waits for a grade and the third has one. */
async function homework(course, people, words) {
  const { title, about, text, file, feedback } = words.assignment;
  const [, section] = await people.teacher.call('GET', `/courses/courses/${course.id}/sections`);
  const settings = { about, due_at: inDays(6, 21), hand_in: 'both', max_files: 2, max_words: 500, drafts: true, max_grade: 10, pass_grade: 5 };
  const module = await people.teacher.call('POST', `/activities/sections/${section.id}/course-modules`, { type: 'activity_assignment', title, settings });
  const works = `/activity_assignment/assignments/${module.id}`;
  const bytes = Buffer.from(file[1]);
  for (const who of ['nora', 'tomas', 'iris']) {
    const { call } = people[who];
    const upload = await call('POST', '/files/uploads', { area: 'activity_assignment.work', scope: module.scope, name: file[0], size: bytes.length });
    await call('PUT', `/files/uploads/${upload.id}`, bytes);
    const { id } = await call('POST', `/files/uploads/${upload.id}`, {});
    await call('PUT', `${works}/work`, { text, files: [id], declared: false, hand_in: who !== 'nora' }, { version: 0 });
  }
  const { version } = await people.teacher.call('GET', `${works}/submissions/${people.iris.id}`);
  await people.teacher.call('PUT', `${works}/submissions/${people.iris.id}/grade`, { work_version: version, value: '8.5', feedback, files: [] }, { version: 0 });
  return `/courses/${course.id}/activities/${module.id}`;
}

/** Makes what a language needs, photographs it and takes it away. */
async function shoot(language, browser) {
  const words = WORDS[language];
  const texts = textsOf(language);
  const t = (key) => texts[key] ?? key;
  const admin = await signIn(env.KAMPUS_E2E_USER, env.KAMPUS_E2E_PASSWORD);
  const { campus } = await admin.call('GET', '/identity/me');
  const { installed } = await admin.call('GET', '/customise/languages');
  if (!installed.includes(language)) throw new Error(`the campus has no ${language} installed`);
  await takeAway(admin, campus);
  try {
    const people = await makePeople(admin, campus);
    const roles = await admin.call('GET', `/access/scopes/${campus}/roles`);
    const role = (name) => roles.find((one) => one.short_name === name).id;
    await admin.call('POST', `/access/scopes/${campus}/grants`, { principal: people.manager.id, role: role('campus_administrator') });
    const course = await fillCourse(admin, campus, people, words);
    await grade(admin, course, people, words);
    const [own] = await people.nora.call('GET', `/access/scopes/${campus}/abilities`);
    await people.nora.call('POST', '/identity/me/tokens', { name: words.token, scopes: [{ permission: own.code, scope: campus }] });
    await people.nora.call('POST', '/privacy/requests', { kind: 'export' });

    const button = (page, name) => page.getByRole('button', { name, exact: true });
    const at = `/courses/${course.id}`;
    let asked;
    /** The address of the assignment or of a page of it; the first screenshot that asks makes it. */
    const assignment = (page = '') => async () => (asked ??= await homework(course, people, words)) + page;
    /** Each screenshot: its name, who sees it, its address or what gives it, and what is done before taking it. */
    const shots = [
      ['sign-in', null, '/sign-in'],
      ['home', 'nora', '/'],
      ['my-courses', 'nora', '/my-courses'],
      ['catalogue', 'nora', '/courses'],
      ['course', 'nora', at],
      ['joining-a-course', 'omar', at],
      ['account-access', 'nora', '/account?tab=access'],
      ['account-privacy', 'nora', '/account?tab=privacy'],
      ['course-content', 'teacher', `${at}/content`, null, (page) => button(page, t('builder.actions.of').replace('{name}', words.modules[0][1])).click()],
      ['participants', 'teacher', `${at}/participants`],
      ['ways-in', 'teacher', `${at}/participants?tab=methods`, () => people.omar.call('POST', `/enrol/enrolment-instances/${course.asking}/self`, { message: words.message })],
      ['grader-report', 'teacher', `${at}/grades`],
      ['scales-and-letters', 'teacher', `${at}/grades?tab=scales`],
      ['progress', 'teacher', `${at}/progress`],
      ['course-reports', 'teacher', `${at}/reports`],
      ['administration', 'manager', '/admin'],
      ['campus-report', 'manager', '/admin/reports/users.monthly'],
      ['accounts', 'manager', '/admin/people?q=example.org'],
      [
        'deletion-request',
        'manager',
        '/admin/privacy/requests?state=awaiting_approval',
        () => people.tomas.call('POST', '/privacy/requests', { kind: 'deletion', reason: words.deletion }),
        (page) => page.getByRole('button', { name: new RegExp('Rey$') }).click(),
      ],
      [
        'policy',
        'manager',
        '/admin/privacy/policies',
        null,
        async (page) => {
          await button(page, t('admin.privacy.policy.add')).first().click();
          const [title, ...paragraphs] = words.policy;
          await page.getByRole('textbox', { name: t('admin.privacy.policy.title') }).fill(title);
          await page.locator('[role=dialog] [contenteditable=true]').click();
          for (const [n, paragraph] of paragraphs.entries()) {
            if (n) await page.keyboard.press('Enter');
            await page.keyboard.type(paragraph);
          }
        },
      ],
      ['grading', 'manager', '/admin/courses/grading'],
      ['role', 'manager', `/admin/roles/${role('teacher')}`],
      [
        'activity-log',
        'manager',
        `/admin/system/activity?person=${people.manager.id}`,
        async () => {
          for (const one of ['iris', 'omar']) await people.manager.call('POST', `/access/scopes/${course.scope}/grants`, { principal: people[one].id, role: role('non_editing_teacher') });
        },
      ],
      ['schedules', 'manager', '/admin/system/schedules'],
      [
        'mail-preview',
        'manager',
        '/admin/communication/notifications',
        null,
        async (page) => {
          await button(page, t('admin.notifications.templates.preview.open')).click();
          const mail = page.locator('[role=dialog] iframe');
          await mail.waitFor();
          await mail.evaluate((frame) => (frame.srcdoc = frame.srcdoc.replace(/https?:\/\/localhost(:\d+)?/g, 'https://campus.example.org')));
        },
      ],
      ['assignment', 'nora', assignment(), null, (page) => page.setViewportSize({ width: 1280, height: 1480 })],
      ['submissions', 'teacher', assignment('/submissions')],
      ['report-participation', 'teacher', async () => `${at}/reports/progress.participation?activity=${(await assignment()()).split('/').pop()}`],
      ['grading-assignment', 'teacher', assignment(`/submissions?person=${people.iris.id}`)],
      [
        'report-schedule',
        'teacher',
        `${at}/reports/progress.completion`,
        null,
        async (page) => {
          await button(page, t('reports.schedule')).click();
          const dialog = page.getByRole('dialog', { name: t('reports.schedule') });
          for (const { id } of [people.teacher, people.manager]) {
            const found = dialog.getByRole('list', { name: t('people.found') });
            const [, given, family] = PEOPLE.find(([key]) => people[key].id === id);
            await found.getByRole('button', { name: `${given} ${family}` }).click();
          }
        },
      ],
      [
        'grading-in-the-list',
        'teacher',
        assignment('/submissions'),
        null,
        async (page) => {
          await button(page, t('activity_assignment.quick')).click();
          const grades = page.locator('input[data-quick-grade]');
          for (const [at, grade] of [[1, '7'], [2, language === 'es' ? '9,5' : '9.5']]) await grades.nth(at).fill(grade);
        },
      ],
      [
        'grades-sheet',
        'teacher',
        assignment('/submissions'),
        null,
        async (page) => {
          await button(page, t('activity_assignment.more')).click();
          await page.getByRole('menuitem', { name: t('activity_assignment.sheet.in') }).click();
          const lines = [['iris', '9'], ['nora', '6.5'], ['omar', ''], ['tomas', '7']].map(([who, grade]) => `${people[who].id};${grade}`);
          await page.locator('[role=dialog] input[type=file]').setInputFiles({ name: 'grades.csv', mimeType: 'text/csv', buffer: Buffer.from(['id;grade', ...lines].join('\n')) });
          await page.locator('[role=dialog] table').waitFor();
        },
      ],
    ];
    fs.mkdirSync(path.join(output, language), { recursive: true });
    for (const [name, who, address, before, act] of shots) {
      if (names.length && !names.includes(name)) continue;
      await before?.();
      const context = await browser.newContext({
        baseURL: base,
        viewport: { width: 1280, height: 800 },
        locale: language === 'es' ? 'es-ES' : 'en-GB',
        timezoneId: 'Europe/Madrid',
        colorScheme: 'light',
        reducedMotion: 'reduce',
        bypassCSP: true,
        storageState: who ? await people[who].state() : undefined,
      });
      const page = await context.newPage();
      page.setDefaultTimeout(90_000);
      try {
        await page.goto(typeof address === 'string' ? address : await address(), { waitUntil: 'networkidle', timeout: 90_000 });
        await page.addStyleTag({ content: 'nextjs-portal { display: none }' });
        await act?.(page);
        await page.waitForTimeout(1200);
        const failed = await page.getByRole('button', { name: t('error.retry') }).count();
        if (failed) throw new Error('the page shows a failure');
        await sharp(await page.screenshot()).png({ palette: true, compressionLevel: 9 }).toFile(path.join(output, language, `${name}.png`));
        console.log(language, name);
      } catch (failure) {
        process.exitCode = 1;
        console.error(language, name, 'not taken:', failure.message);
      } finally {
        await context.close();
      }
    }
  } finally {
    await takeAway(admin, campus);
  }
}

const browser = await chromium.launch();
try {
  for (const language of only ? [only] : Object.keys(WORDS)) await shoot(language, browser);
} finally {
  await browser.close();
}
