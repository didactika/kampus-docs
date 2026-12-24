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
 * Writes the reference pages of the handbook from what the Kampus repository generates or declares: the snapshot of
 * what every module of the build declares (`docs/03-design/reference.json`), the document of the HTTP API
 * (`web/sdk/openapi.json`), both kept equal to the build by server tests, and the components and the icons of the
 * design system (`web/ui`). So these pages never drift from the code.
 */
import fs from 'node:fs';
import path from 'node:path';

/**
 * Escapes a value for a Markdown table cell.
 *
 * @param {unknown} value Any value.
 * @returns {string} The text of the cell.
 */
const cell = (value) => String(value ?? '').replaceAll('|', '\\|').replaceAll('\n', ' ');

/**
 * Formats a list as inline code, or a dash when it is empty.
 *
 * @param {readonly string[]} items Items.
 * @returns {string} The cell.
 */
const codes = (items) => (items.length === 0 ? '—' : items.map((i) => `\`${i}\``).join(', '));

/**
 * Builds a Markdown table.
 *
 * @param {readonly string[]} head Column names.
 * @param {readonly (readonly string[])[]} rows Cells.
 * @returns {string} The table.
 */
const table = (head, rows) =>
  [`| ${head.join(' | ')} |`, `| ${head.map(() => '---').join(' | ')} |`, ...rows.map((r) => `| ${r.map(cell).join(' | ')} |`)].join('\n');

/**
 * Describes what a setting accepts.
 *
 * @param {{type: string, default: unknown, options?: string[], min?: number, max?: number, of?: string}} accepts The kind.
 * @returns {string} A short description.
 */
const accepted = (accepts) => {
  switch (accepts.type) {
    case 'boolean':
      return `yes or no (default \`${accepts.default}\`)`;
    case 'choice':
      return `one of ${codes(accepts.options ?? [])} (default \`${accepts.default}\`)`;
    case 'integer':
      return `a whole number from ${accepts.min} to ${accepts.max} (default \`${accepts.default}\`)`;
    case 'rich_text':
      return `text with format, up to ${accepts.max} characters of HTML`;
    case 'plugin':
      return `an installed plugin of the type \`${accepts.of}\` (default \`${accepts.default}\`)`;
    default:
      return `text up to ${accepts.max} characters${accepts.default ? ` (default \`${accepts.default}\`)` : ''}`;
  }
};

/**
 * A size in the largest unit that keeps it whole.
 *
 * @param {number} size Bytes.
 * @returns {string} The text.
 */
const bytes = (size) => (size >= 1024 ** 3 && size % 1024 ** 3 === 0 ? `${size / 1024 ** 3} GB` : size >= 1024 ** 2 ? `${Math.round(size / 1024 ** 2)} MB` : `${Math.round(size / 1024)} KB`);

/**
 * One page of the reference: a section per module that declares something of its kind.
 *
 * @param {object} page The page.
 * @param {string} page.title Title.
 * @param {string} page.description Description.
 * @param {number} page.order Place in the sidebar.
 * @param {string} page.lead The paragraph under the title.
 * @param {readonly object[]} modules The modules of the reference.
 * @param {(module: object) => string | null} section The body of a module, or null when it declares nothing.
 * @param {string} version The version of Kampus.
 * @returns {string} The Markdown of the page.
 */
const page = ({ title, description, order, lead }, modules, section, version) => {
  const parts = modules.map((m) => [m, section(m)]).filter(([, body]) => body);
  return `---\ntitle: ${title}\ndescription: ${description}\nsidebar:\n  order: ${order}\n---\n\n<!-- Generated from the declarations of Kampus ${version}; do not edit. -->\n\n${lead}\n\n${parts
    .map(([m, body]) => `## \`${m.name}\`\n\n${m.summary}.\n\n${body}`)
    .join('\n\n')}\n`;
};

/**
 * What a module declares of a kind; nothing when the snapshot is of a version that did not write it.
 *
 * @param {object} module A module of the reference.
 * @param {string} kind The key of the kind.
 * @returns {readonly object[]} The declarations.
 */
const of = (module, kind) => module[kind] ?? [];

/**
 * Writes the declared values of something that is configured where it is placed.
 *
 * @param {readonly object[]} settings The settings.
 * @returns {string} A cell with one per line, or a dash.
 */
const configured = (settings) => (settings.length === 0 ? '—' : settings.map((s) => `\`${s.key}\`${s.required ? ' (required)' : ''}: ${accepted(s.accepts)}`).join('<br/>'));

/**
 * One page about several kinds of declaration: in the section of each module, a table for each kind it declares.
 *
 * @param {object} about The page, as `page` takes it.
 * @param {readonly object[]} modules The modules of the reference.
 * @param {readonly {kind: string, title: string, note?: string, head: readonly string[], row: (declaration: object) => readonly string[]}[]} kinds The kinds, in order.
 * @param {string} version The version of Kampus.
 * @returns {string | null} The page, or null when no module declares any of them.
 */
const kindsPage = (about, modules, kinds, version) => {
  if (!modules.some((m) => kinds.some(({ kind }) => of(m, kind).length > 0))) return null;
  const section = (m) => kinds.filter(({ kind }) => of(m, kind).length > 0).map(({ kind, title, head, row }) => `### ${title}\n\n${table(head, of(m, kind).map(row))}`).join('\n\n') || null;
  return page(about, modules, section, version);
};

/**
 * The size of a widget on a kind of page.
 *
 * @param {{page_kind: string, min: number[], default: number[], max: number[], grows?: boolean}} size The size.
 * @returns {string} The text of the cell.
 */
const sized = (size) => {
  const cells = ([columns, rows]) => `${columns}×${rows}`;
  const fixed = cells(size.min) === cells(size.max);
  return `\`${size.page_kind}\`: ${fixed ? cells(size.default) : `${cells(size.min)} to ${cells(size.max)}, ${cells(size.default)} at first`}${size.grows ? ', as tall as its content' : ''}`;
};

/**
 * Writes the adapters of the build with the options each takes.
 *
 * @param {readonly object[] | undefined} adapters The adapters of the reference.
 * @param {string} version The version of Kampus.
 * @returns {string | null} The page, or null when the snapshot has none.
 */
const adaptersPage = (adapters, version) => {
  if (!adapters?.length) return null;
  const ports = [...new Set(adapters.map((a) => a.port))].sort();
  const one = (a) => `### \`${a.name}\`\n\n${a.summary}. Serves ${codes(a.schemes.map((s) => `${s}://`))}.${a.options.length ? `\n\n${table(['Option', 'In the environment', 'What it is', 'Kind', 'Required'], a.options.map((o) => [`\`${a.port}.${o.name}\``, `\`KAMPUS_${a.port}_${o.name}\``.toUpperCase(), o.summary.replaceAll('<', '&lt;'), o.kind, o.required ? 'yes' : 'no']))}` : ' It takes no options besides its address.'}`;
  const parts = ports.map((port) => `## ${port[0].toUpperCase()}${port.slice(1)}\n\nChosen by the address in \`${port}.url\`, or \`KAMPUS_${port.toUpperCase()}_URL\`.\n\n${adapters.filter((a) => a.port === port).map(one).join('\n\n')}`);
  return `---\ntitle: Adapters\ndescription: Every adapter of Kampus, the addresses it serves and the options it takes in the configuration.\nsidebar:\n  order: 9\n---\n\n<!-- Generated from the declarations of Kampus ${version}; do not edit. -->\n\nAn adapter connects Kampus to a service. The operator chooses one for each port by the scheme of its address; a **secret** never shows in the logs. How to write one is in [the tutorial of adapters](/plugin-developers/tutorials/adapter/).\n\n${parts.join('\n\n')}\n`;
};

/**
 * The name of what a request or an answer carries, from its schema.
 *
 * @param {any} content The `content` of a request or an answer of the OpenAPI document.
 * @returns {string} The type as code, its media type, or a dash when it carries nothing.
 */
const carried = (content) => {
  const [media, body] = Object.entries(content ?? {})[0] ?? [];
  if (!media) return '—';
  if (media !== 'application/json') return `\`${media}\``;
  const name = (schema) => {
    if (!schema) return 'JSON';
    if (schema.$ref) return schema.$ref.split('/').pop();
    if (schema.type === 'array') return `${name(schema.items)}[]`;
    return schema.title ?? 'JSON';
  };
  return `\`${name(body.schema)}\``;
};

/**
 * Writes the operations of the HTTP API, a section per module.
 *
 * @param {string} repo The Kampus repository.
 * @param {readonly object[]} modules The modules of the reference, for their order and summaries.
 * @param {string} version The version of Kampus.
 * @returns {string | null} The page, or null without the document.
 */
const operationsPage = (repo, modules, version) => {
  const source = path.join(repo, 'web/sdk/openapi.json');
  if (!fs.existsSync(source)) return null;
  const { paths } = JSON.parse(fs.readFileSync(source, 'utf8'));
  const byModule = new Map();
  for (const [route, methods] of Object.entries(paths)) {
    const module = route.split('/')[1];
    for (const [method, operation] of Object.entries(methods)) {
      if (!['get', 'post', 'put', 'patch', 'delete'].includes(method)) continue;
      const [status, answer] = Object.entries(operation.responses).find(([code]) => /^[23]/.test(code)) ?? ['', {}];
      byModule.set(module, [
        ...(byModule.get(module) ?? []),
        [`\`${method.toUpperCase()} ${route}\`<br/>${operation.summary ?? ''}`, carried(operation.requestBody?.content), `${status} ${carried(answer.content)}`],
      ]);
    }
  }
  return page(
    {
      title: 'HTTP API',
      description: 'Every operation of the HTTP API of Kampus, by module, with what it takes and answers.',
      order: 11,
      lead: 'Every path is under `/api/v1`. A server gives the complete description, with every schema, at `/api/v1/openapi.json` (see [the API description](/integrators/api-description/)); the types named here are its schemas, and those of `@kampus/sdk`. How to call it is in [calling the API](/integrators/calling-the-api/), and how a plugin adds routes in [HTTP routes](/plugin-developers/apis/http/).',
    },
    modules,
    (m) => (byModule.has(m.name) ? table(['Operation', 'Takes', 'Answers'], byModule.get(m.name)) : null),
    version,
  );
};

/**
 * Writes the components and patterns of the design system with their props, from their types and doc comments.
 *
 * @param {string} repo The Kampus repository.
 * @param {string} version The version of Kampus.
 * @returns {string | null} The page, or null without the design system.
 */
const componentsPage = (repo, version) => {
  const root = path.join(repo, 'web/ui/src');
  if (!fs.existsSync(root)) return null;
  const parts = [];
  for (const [folder, title] of [['components', 'Components'], ['patterns', 'Patterns']]) {
    const found = [];
    for (const name of fs.readdirSync(path.join(root, folder)).sort()) {
      const file = path.join(root, folder, name, `${name}.tsx`);
      if (!fs.existsSync(file)) continue;
      const text = fs.readFileSync(file, 'utf8').replaceAll('\r\n', '\n');
      const example = text.match(/\/\*\* `(<[^\n]*)` \*\//)?.[1];
      const about = (text.split('SPDX-License-Identifier')[1] ?? '').match(/\/\*\*([\s\S]*?)\*\//)?.[1].replace(/\n \* ?/g, ' ').trim() ?? '';
      const aliases = new Map([...text.matchAll(/^export type (\w+) = ((?:"[^"]+"(?: \| )?)+);$/gm)].map((m) => [m[1], m[2]]));
      const props = [];
      for (const [, owner, body] of text.matchAll(/^export interface (\w+Props)[^{]*\{\n([\s\S]*?)\n\}/gm)) {
        // Only the props at the first level: those of a group of texts are read with their group.
        for (const m of body.matchAll(/(?:^ {2}\/\*\* ([^\n]*?) \*\/\n)?^ {2}readonly (\w+)(\??): (\{[\s\S]*?^ {2}\}|[^\n]*?);/gm)) {
          props.push([`\`${m[2]}\``, `\`${(aliases.get(m[4]) ?? m[4]).replace(/\s+/g, ' ').replaceAll('readonly ', '')}\``, m[3] ? 'no' : 'yes', m[1] ?? (owner === `${name}Props` ? '' : owner)]);
        }
      }
      found.push(`### ${name}\n\n${about}${example ? `\n\n\`\`\`tsx\n${example}\n\`\`\`` : ''}${props.length ? `\n\n${table(['Prop', 'Type', 'Required', 'What it is'], props)}` : ''}`);
    }
    parts.push(`## ${title}\n\n${found.join('\n\n')}`);
  }
  return `---\ntitle: Design system components\ndescription: Every component and pattern of @kampus/ui with its props, from their types.\nsidebar:\n  order: 12\n---\n\n<!-- Generated from the types of Kampus ${version}; do not edit. -->\n\nWhat \`@kampus/ui\` exports, for the pages of the client and of plugins. When to use each one is in [the design system](/plugin-developers/client/design-system/). A component that builds on one of MUI also takes the props of that one.\n\n${parts.join('\n\n')}\n`;
};

/**
 * Writes the icons of the design system, drawn, by name.
 *
 * @param {string} repo The Kampus repository.
 * @param {string} version The version of Kampus.
 * @returns {string | null} The page, or null without the icons.
 */
const iconsPage = (repo, version) => {
  const source = path.join(repo, 'web/ui/src/icons/symbols.generated.ts');
  if (!fs.existsSync(source)) return null;
  const icons = [...fs.readFileSync(source, 'utf8').matchAll(/^ {2}(\w+): '(<svg [^']*)',$/gm)].sort((a, b) => a[1].localeCompare(b[1]));
  const list = icons.map(([, name, svg]) => `<li>${svg.replace('<svg ', '<svg aria-hidden="true" ')}<code>${name}</code></li>`).join('\n');
  return `---\ntitle: Icons\ndescription: Every icon of the design system, by the name a declaration or a component gives.\nsidebar:\n  order: 13\n---\n\n<!-- Generated from the icons of Kampus ${version}; do not edit. -->\n\nThe ${icons.length} icons of \`@kampus/ui\`, from Material Symbols (rounded). Write their name in \`icon\` of a declaration or in \`<Icon name="…" />\`. How a plugin brings one of its own is in [icons](/plugin-developers/client/icons/).\n\n<ul class="k-icons">\n${list}\n</ul>\n`;
};

/**
 * Writes what an installable plugin may ask of the campus and what it answers, from the interfaces the host reads.
 *
 * @param {string} repo The Kampus repository.
 * @param {string} version The version of Kampus.
 * @returns {string | null} The page, or null without the interfaces.
 */
const interfacesPage = (repo, version) => {
  const source = path.join(repo, 'crates/plugin-host/wit/kampus.wit');
  if (!fs.existsSync(source)) return null;
  const text = fs.readFileSync(source, 'utf8').replaceAll('\r\n', '\n');
  const contract = text.match(/^package kampus:plugin@([\d.]+);/m)?.[1] ?? '';
  const said = (comment) => (comment ?? '').replace(/^ *\/\/\/ ?/gm, '').replace(/\n/g, ' ').trim();
  const blocks = [...text.matchAll(/^((?:\/\/\/[^\n]*\n)*)(interface|world) ([\w-]+) \{\n([\s\S]*?)\n\}/gm)].map(([, about, kind, name, body]) => ({ about: said(about), kind, name, body }));
  const exported = new Set(blocks.filter((b) => b.kind === 'world').flatMap((b) => [...b.body.matchAll(/^ *export ([\w-]+);/gm)].map((m) => m[1])));
  const section = ({ about, name, body }) => {
    const functions = [...body.matchAll(/((?:^ {2}\/\/\/[^\n]*\n)*)^ {2}([\w-]+): func([^;]*);/gm)].map(([, comment, name, signature]) => [`\`${name}${signature}\``, said(comment)]);
    const types = body
      .replace(/((?:^ {2}\/\/\/[^\n]*\n)*)^ {2}[\w-]+: func[^;]*;\n?/gm, '')
      .replace(/^ {2}use [^;]*;\n?/gm, '')
      .replace(/^ {2}/gm, '')
      .replace(/\n{3,}/g, '\n\n')
      .trim();
    return `### ${name}\n\n${about}${functions.length ? `\n\n${table(['Function', 'What it does'], functions)}` : ''}${types ? `\n\n\`\`\`text\n${types}\n\`\`\`` : ''}`;
  };
  const interfaces = blocks.filter((b) => b.kind === 'interface');
  const asked = interfaces.filter((b) => !exported.has(b.name));
  const answered = interfaces.filter((b) => exported.has(b.name));
  return `---\ntitle: Interfaces of installable plugins\ndescription: What a plugin installed on a running campus may ask of it, and what it answers, from the interfaces the campus reads.\nsidebar:\n  order: 14\n---\n\n<!-- Generated from the interfaces of Kampus ${version}; do not edit. -->\n\nVersion ${contract} of the contract between a campus and the plugins that are [installed on it](/plugin-developers/installable/). In Rust, \`kampus-sdk\` gives them as functions; another language takes them from [the file itself](https://github.com/didactika/kampus/blob/release/0.1.0/crates/plugin-host/wit/kampus.wit). Which capability opens each one is in [the manifest](/plugin-developers/installable/manifest/#capabilities).\n\n## What a plugin may ask\n\n${asked.map(section).join('\n\n')}\n\n## What a plugin answers\n\n${answered.map(section).join('\n\n')}\n`;
};

/**
 * Writes the reference pages when the snapshot exists.
 *
 * @param {string} repo The Kampus repository.
 * @param {(file: string, text: string) => void} write Writes a file only when it changes.
 * @returns {number} How many modules the reference has, or 0 without a snapshot.
 */
export function writeReference(repo, write) {
  const source = path.join(repo, 'docs/03-design/reference.json');
  if (!fs.existsSync(source)) return 0;
  const { version, modules, adapters } = JSON.parse(fs.readFileSync(source, 'utf8'));
  const dir = path.resolve('src/content/docs/reference');
  fs.mkdirSync(dir, { recursive: true });
  const pages = {
    'permissions.md': page(
      {
        title: 'Permissions',
        description: 'Every permission of Kampus, its kind, its risks, the lowest scope it applies to and the roles that grant it.',
        order: 1,
        lead: 'A permission is allowed, denied or forbidden in a scope by the roles a person holds there (see [roles and permissions](/administrators/roles-and-permissions/)). **Granted by** lists the role templates that allow it out of the box; a campus can change them.',
      },
      modules,
      (m) =>
        m.permissions.length === 0
          ? null
          : table(
              ['Permission', 'Kind', 'Risks', 'Lowest scope', 'Granted by'],
              m.permissions.map((p) => [`\`${p.code}\``, p.kind, codes(p.risks), p.lowest_scope, codes(p.granted_by)]),
            ),
      version,
    ),
    'settings.md': page(
      {
        title: 'Settings',
        description: 'Every setting of Kampus, what it accepts, where it can be set and who may change it.',
        order: 2,
        lead: 'A setting is resolved through the scopes, from the platform down to the place where it is read; a lower scope overrides a higher one unless the higher one locks it. **Levels** are the scopes where it can be set.',
      },
      modules,
      (m) =>
        m.settings.length === 0
          ? null
          : table(
              ['Setting', 'What it does', 'Accepts', 'Levels', 'Permission', 'Restart'],
              m.settings.map((s) => [`\`${s.key}\``, s.summary, accepted(s.accepts), codes(s.levels), `\`${s.permission}\``, s.restart_required ? 'yes' : 'no']),
            ),
      version,
    ),
    'features-and-terms.md': page(
      {
        title: 'Features and terms',
        description: 'The features a scope turns on or off, and the terms a campus can rename.',
        order: 3,
        lead: 'Features are turned on or off per scope, and locked for the scopes below. Terms are the names of things a campus can change, in each language.',
      },
      modules,
      (m) => {
        const parts = [];
        if (m.flags.length > 0) parts.push(`### Features\n\n${table(['Feature', 'What it does', 'On by default'], m.flags.map((f) => [`\`${f.code}\``, f.summary, f.default ? 'yes' : 'no']))}`);
        if (m.terms.length > 0)
          parts.push(
            `### Terms\n\n${table(
              ['Term', 'Language', 'Singular', 'Plural'],
              m.terms.flatMap((term) => term.forms.map((f) => [`\`${term.code}\``, f.language, f.singular, f.plural])),
            )}`,
          );
        return parts.length === 0 ? null : parts.join('\n\n');
      },
      version,
    ),
    'events.md': page(
      {
        title: 'Events',
        description: 'Every event Kampus publishes, its version, its fields and whether it is audited.',
        order: 4,
        lead: 'Modules publish events after their changes commit; listeners in other modules and plugins react to them. **Personal fields** are removed when the person is forgotten; **audited** events are kept in the audit log.',
      },
      modules,
      (m) =>
        m.events.length === 0
          ? null
          : table(
              ['Event', 'Version', 'What happened', 'Fields', 'Personal fields', 'Audited'],
              m.events.map((e) => [`\`${e.code}\``, e.version, e.summary, codes(e.fields), codes(e.personal_fields), e.audited ? 'yes' : 'no']),
            ),
      version,
    ),
    'notifications.md': page(
      {
        title: 'Notifications',
        description: 'Every type of notification, the channels it can use and whether people can turn it off.',
        order: 5,
        lead: 'People choose the channels of each type in their notification preferences; a **required** type cannot be turned off.',
      },
      modules,
      (m) =>
        m.notification_types.length === 0
          ? null
          : table(
              ['Type', 'What it tells', 'Channels', 'Required'],
              m.notification_types.map((n) => [`\`${n.code}\``, n.summary, codes(n.channels), n.required ? 'yes' : 'no']),
            ),
      version,
    ),
    'jobs.md': page(
      {
        title: 'Jobs',
        description: 'Every background job of Kampus, its attempts and its schedule.',
        order: 6,
        lead: 'Jobs run in the `worker` role; scheduled ones are fired by the `scheduler` role (see [operators](/operators/#background-jobs)). Schedules can be changed with `kampus-server tasks schedule`.',
      },
      modules,
      (m) =>
        m.jobs.length === 0
          ? null
          : table(
              ['Job', 'What it does', 'Attempts', 'Schedule'],
              m.jobs.map((j) => [`\`${j.code}\``, j.summary, j.max_attempts, j.schedule ? `\`${j.schedule.cron}\` ${j.schedule.time_zone}` : 'on demand']),
            ),
      version,
    ),
  };
  const pagesOfCampus = kindsPage(
    {
      title: 'Pages, widgets and outlines',
      description: 'The pages arranged with widgets, the widgets with their sizes and settings, the outlines of courses, the menus and the kinds of record with fields.',
      order: 7,
      lead: 'What a campus arranges without code (see [customisation](/administrators/customisation/)). A **widget** goes on the kinds of page it names, within its sizes in columns×rows; an **outline** presents the content of a course. How a plugin adds them is in [widgets](/plugin-developers/types/widget/) and [outlines](/plugin-developers/types/outline/).',
    },
    modules,
    [
      { kind: 'widgets', title: 'Widgets', head: ['Widget', 'What it shows', 'Sizes', 'Settings'], row: (w) => [`\`${w.code}\`${w.required ? '<br/>on every page' : w.single ? '<br/>once in a page' : ''}`, w.summary, w.sizes.map(sized).join('<br/>'), configured(w.settings)] },
      { kind: 'outlines', title: 'Outlines', head: ['Outline', 'How it presents a course'], row: (o) => [`\`${o.code}\``, o.summary] },
      { kind: 'page_kinds', title: 'Kinds of page', head: ['Page', 'What it is', 'Grid', 'Arranged by each person'], row: (p) => [`\`${p.code}\``, p.summary, `${p.columns} columns, rows of ${p.row} pixels`, p.personal ? 'yes' : 'no'] },
      { kind: 'menu_kinds', title: 'Menus', head: ['Menu', 'What it is'], row: (k) => [`\`${k.code}\``, k.summary] },
      { kind: 'field_kinds', title: 'Records with fields of the campus', head: ['Record', 'What it is'], row: (k) => [`\`${k.code}\``, k.summary] },
    ],
    version,
  );
  const activities = kindsPage(
    {
      title: 'Activities, conditions and rules',
      description: 'The types of activity with their settings, the kinds of access condition, the rules of progress and the actions of rules.',
      order: 8,
      lead: 'What the sections of a course hold, what may be required before a person enters, and what a rule of the campus can do. How a plugin adds a type or a condition is in [activity types](/plugin-developers/types/activity/), and an action in [customisation](/plugin-developers/apis/customisation/#actions-for-rules).',
    },
    modules,
    [
      { kind: 'activity_types', title: 'Types of activity', head: ['Type', 'What it is', 'Kind', 'Supports', 'Settings'], row: (a) => [`\`${a.code}\``, a.summary, a.kind, codes(a.features), configured(a.settings)] },
      { kind: 'condition_kinds', title: 'Access conditions', head: ['Condition', 'What it asks'], row: (c) => [`\`${c.code}\``, c.summary] },
      { kind: 'progress_rules', title: 'Rules of progress', head: ['Rule', 'Of the type', 'What it asks'], row: (r) => [`\`${r.code}\``, `\`${r.activity_type}\``, r.summary] },
      { kind: 'rule_actions', title: 'Actions of rules', head: ['Action', 'What it does', 'Filled in by whoever writes the rule', 'Fields the event must have', 'Permission'], row: (a) => [`\`${a.code}\``, a.summary, configured(a.params), codes(a.needs), `\`${a.permission}\``] },
    ],
    version,
  );
  const data = kindsPage(
    {
      title: 'Files, privacy and commands',
      description: 'The areas files are kept in, the personal data each component keeps, the preferences of a person and the commands for the operator.',
      order: 10,
      lead: 'What each component keeps, and what the operator can run. A **privacy handler** exports and erases the personal data it names when a person asks for it. How a plugin declares them is in [files](/plugin-developers/apis/files/), [privacy](/plugin-developers/apis/privacy/), [settings](/plugin-developers/apis/settings/#preferences-of-a-person) and [commands](/plugin-developers/apis/commands/).',
    },
    modules,
    [
      { kind: 'file_areas', title: 'File areas', head: ['Area', 'What it holds', 'Largest file', 'Types', 'Permission to upload'], row: (a) => [`\`${a.code}\``, a.summary, bytes(a.max_size), codes(a.allowed_types), `\`${a.upload_permission}\``] },
      { kind: 'privacy_handlers', title: 'Personal data', head: ['Handler', 'What it keeps, and why'], row: (h) => [`\`${h.code}\``, h.purpose] },
      { kind: 'preferences', title: 'Preferences of a person', head: ['Preference', 'What it is', 'Accepts'], row: (p) => [`\`${p.key}\``, p.summary, accepted(p.accepts)] },
      { kind: 'commands', title: 'Commands', head: ['Command', 'What it does'], row: (c) => [`\`${c.usage}\``, c.summary] },
    ],
    version,
  );
  const optional = {
    'pages-and-widgets.md': pagesOfCampus,
    'activities-and-rules.md': activities,
    'adapters.md': adaptersPage(adapters, version),
    'data-and-commands.md': data,
    'http-api.md': operationsPage(repo, modules, version),
    'components.md': componentsPage(repo, version),
    'icons.md': iconsPage(repo, version),
    'plugin-interfaces.md': interfacesPage(repo, version),
  };
  for (const [file, text] of Object.entries({ ...pages, ...optional })) if (text) write(path.join(dir, file), text);
  return modules.length;
}
