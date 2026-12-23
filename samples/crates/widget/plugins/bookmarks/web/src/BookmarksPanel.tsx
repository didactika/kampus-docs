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
// @package   kampus-widget-bookmarks
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

"use client";

/** The links of the person, with a form to keep another and a button to remove each. */

import Box from "@mui/material/Box";
import Card from "@mui/material/Card";
import IconButton from "@mui/material/IconButton";
import Link from "@mui/material/Link";
import List from "@mui/material/List";
import ListItem from "@mui/material/ListItem";
import ListItemText from "@mui/material/ListItemText";
import Stack from "@mui/material/Stack";
import Tooltip from "@mui/material/Tooltip";
import Typography from "@mui/material/Typography";
import { useId, useState, type FormEvent } from "react";

import { Button, Icon, TextField, useToast } from "@kampus/ui";
import { EmptyState, useI18n } from "@kampus/web/host/client";

import { Refused, keep, remove, type Bookmark } from "./api";

/** `<BookmarksPanel first={page.items} />` */
export function BookmarksPanel({ first }: { readonly first: readonly Bookmark[] }) {
  const { t, day } = useI18n();
  const toast = useToast();
  const heading = useId();
  const [links, setLinks] = useState(first);
  const [wrong, setWrong] = useState<readonly string[]>([]);
  const [busy, setBusy] = useState(false);

  /** Says what the API refused: under the fields that fail, or as a message. */
  function refused(failure: unknown) {
    const code = failure instanceof Refused ? failure.code : "unknown";
    if (failure instanceof Refused && failure.fields.length > 0) setWrong(failure.fields);
    else toast(t(code === "db.unique_violation" || code === "widget_bookmarks.limit_reached" ? `widget_bookmarks.error.${code}` : "widget_bookmarks.error"), "danger");
  }

  async function add(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    const form = event.currentTarget;
    const data = new FormData(form);
    setBusy(true);
    setWrong([]);
    try {
      const kept = await keep(String(data.get("url")), String(data.get("title")));
      setLinks((current) => [kept, ...current]);
      form.reset();
    } catch (failure) {
      refused(failure);
    } finally {
      setBusy(false);
    }
  }

  async function drop(link: Bookmark) {
    try {
      await remove(link.id);
      setLinks((current) => current.filter((one) => one.id !== link.id));
      toast(t("widget_bookmarks.removed"), "success");
    } catch (failure) {
      refused(failure);
    }
  }

  return (
    <Card component="section" aria-labelledby={heading} sx={{ display: "flex", flexDirection: "column", minBlockSize: 0 }}>
      <Typography id={heading} variant="h4" component="h2" sx={{ px: 2.5, pt: 2 }}>
        {t("widget_bookmarks.name")}
      </Typography>
      <Box component="form" onSubmit={(event: FormEvent<HTMLFormElement>) => void add(event)} noValidate sx={{ px: 2.5, py: 1.5 }}>
        <Stack spacing={1.5}>
          <TextField name="url" type="url" label={t("widget_bookmarks.url")} error={wrong.includes("url") ? t("widget_bookmarks.url.invalid") : undefined} required />
          <TextField name="title" label={t("widget_bookmarks.title")} error={wrong.includes("title") ? t("widget_bookmarks.title.invalid") : undefined} required />
          <Button type="submit" variant="tonal" icon="add" busy={busy}>
            {t("widget_bookmarks.keep")}
          </Button>
        </Stack>
      </Box>
      {links.length === 0 ? (
        <EmptyState compact icon="keep" message={t("widget_bookmarks.empty")} />
      ) : (
        <List dense sx={{ flex: 1, minBlockSize: 0, overflowY: "auto", px: 1 }}>
          {links.map((link) => (
            <ListItem
              key={link.id}
              secondaryAction={
                <Tooltip title={t("widget_bookmarks.remove")}>
                  <IconButton edge="end" color="error" aria-label={t("widget_bookmarks.remove.of", { title: link.title })} onClick={() => void drop(link)}>
                    <Icon name="delete" size="small" />
                  </IconButton>
                </Tooltip>
              }
            >
              <ListItemText
                primary={
                  <Link href={link.url} target="_blank" rel="noopener noreferrer">
                    {link.title}
                  </Link>
                }
                secondary={day(link.created_at)}
              />
            </ListItem>
          ))}
        </List>
      )}
    </Card>
  );
}
