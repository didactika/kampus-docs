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
// @package   kampus-outline-compact
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

/** Every activity of the course in one table: its section, its title, which leads to its page, and how far the reader is with it. */

import Link from "@mui/material/Link";
import Table from "@mui/material/Table";
import TableBody from "@mui/material/TableBody";
import TableCell from "@mui/material/TableCell";
import TableContainer from "@mui/material/TableContainer";
import TableHead from "@mui/material/TableHead";
import TableRow from "@mui/material/TableRow";
import Typography from "@mui/material/Typography";
import NextLink from "next/link";

import { StatusBadge } from "@kampus/ui";
import { isDone, requestI18n, type OutlineProps } from "@kampus/web/host";

/** `sections` and `modules` go together: the activities of a section are at its position in `modules`. */
export async function CompactOutline({ course }: OutlineProps) {
  const { t } = await requestI18n();
  const tracked = new Set(course.tracked);
  const states = new Map(course.progress.map((p) => [p.course_module, p.state as string]));
  const rows = course.sections.flatMap((section, at) => (course.modules[at] ?? []).map((module) => ({ section: section.title ?? t("outline_compact.untitled", { position: at + 1 }), module })));
  if (rows.length === 0) return <Typography color="text.secondary">{t("outline_compact.empty")}</Typography>;
  return (
    <TableContainer>
      <Table size="small" aria-label={t("outline_compact.name")}>
        <TableHead>
          <TableRow>
            <TableCell>{t("outline_compact.section")}</TableCell>
            <TableCell>{t("outline_compact.activity")}</TableCell>
            <TableCell>{t("outline_compact.state")}</TableCell>
          </TableRow>
        </TableHead>
        <TableBody>
          {rows.map(({ section, module }) => {
            const done = isDone(states.get(module.id));
            return (
              <TableRow key={module.id}>
                <TableCell>{section}</TableCell>
                <TableCell>
                  <Link component={NextLink} href={`/courses/${course.course.id}/activities/${module.id}`}>
                    {module.title}
                  </Link>
                </TableCell>
                <TableCell>{tracked.has(module.id) ? <StatusBadge tone={done ? "success" : "neutral"} label={t(done ? "outline_compact.done" : "outline_compact.pending")} /> : null}</TableCell>
              </TableRow>
            );
          })}
        </TableBody>
      </Table>
    </TableContainer>
  );
}
