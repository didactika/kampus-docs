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
// @package   kampus-widget-agenda
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

"use client";

/** The dates of the agenda, with a choice between all of them and those of activities. */

import Card from "@mui/material/Card";
import List from "@mui/material/List";
import ListItem from "@mui/material/ListItem";
import ListItemText from "@mui/material/ListItemText";
import Stack from "@mui/material/Stack";
import Typography from "@mui/material/Typography";
import { useId, useState } from "react";

import { Button, ViewToggle } from "@kampus/ui";
import { EditableText, EmptyState, useI18n } from "@kampus/web/host/client";

import { shownOf, type Item, type Shown } from "./window";

/** The props of `AgendaList`. */
export interface AgendaListProps {
  /** The heading of the widget: a text, one per language, or nothing. */
  readonly heading: unknown;
  /** What comes next, in order. */
  readonly items: readonly Item[];
  /** How many days ahead were read. */
  readonly days: number;
}

/** `<AgendaList heading="" items={…} days={14} />` */
export function AgendaList({ heading, items, days }: AgendaListProps) {
  const { t, date, day } = useI18n();
  const title = useId();
  const [shown, setShown] = useState<Shown>("all");
  const list = shownOf(items, shown);
  return (
    <Card component="section" aria-labelledby={title} sx={{ display: "flex", flexDirection: "column", minBlockSize: 0 }}>
      <Stack direction="row" spacing={1} sx={{ flex: "none", alignItems: "center", justifyContent: "space-between", px: 2.5, pt: 2, pb: 1 }}>
        <EditableText id={title} setting="heading" value={heading} fallback={t("widget_agenda.name")} variant="h4" component="h2" />
        <ViewToggle
          label={t("widget_agenda.show")}
          value={shown}
          onChange={(value) => setShown(value === "activities" ? "activities" : "all")}
          options={[
            { value: "all", label: t("widget_agenda.show.all"), icon: "event" },
            { value: "activities", label: t("widget_agenda.show.activities"), icon: "assignment" },
          ]}
        />
      </Stack>
      <Typography variant="caption" sx={{ px: 2.5, color: "text.secondary" }} aria-live="polite">
        {t("widget_agenda.count", { n: list.length, days })}
      </Typography>
      {list.length === 0 ? (
        <EmptyState compact icon="event_busy" message={t("widget_agenda.empty")} />
      ) : (
        <List dense sx={{ flex: 1, minBlockSize: 0, overflowY: "auto", px: 1 }}>
          {list.map((item) => (
            <ListItem key={`${item.entry ?? item.course_module ?? item.title}-${item.kind}-${item.starts_at}`}>
              <ListItemText primary={item.title} secondary={item.all_day ? day(item.starts_at) : date(item.starts_at)} />
            </ListItem>
          ))}
        </List>
      )}
      <Stack sx={{ flex: "none", px: 2.5, py: 1.5, alignItems: "flex-start" }}>
        <Button variant="text" size="small" href="/calendar">
          {t("widget_agenda.open")}
        </Button>
      </Stack>
    </Card>
  );
}
