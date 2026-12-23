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
// @package   @kampus/activity-poll
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

"use client";

/** The question with its options: to vote, or to change the vote, and with the result once the person may see it. */

import Box from "@mui/material/Box";
import Card from "@mui/material/Card";
import CardContent from "@mui/material/CardContent";
import FormControlLabel from "@mui/material/FormControlLabel";
import LinearProgress from "@mui/material/LinearProgress";
import Radio from "@mui/material/Radio";
import RadioGroup from "@mui/material/RadioGroup";
import Stack from "@mui/material/Stack";
import Typography from "@mui/material/Typography";
import { useId, useState, type FormEvent } from "react";

import type { Schema } from "@kampus/sdk";
import { Button } from "@kampus/ui";
import { browserApi, useAction, useI18n } from "@kampus/web/host/client";

/** `<PollCard module={id} poll={poll} />` */
export function PollCard({ module, poll }: { readonly module: string; readonly poll: Schema<"ActivityPollPoll"> }) {
  const { t } = useI18n();
  const heading = useId();
  const [choice, setChoice] = useState(poll.mine ?? "");
  const { busy, run } = useAction({ refresh: true, words: { "activity_poll.choice_unknown": t("activity_poll.choice.gone") } });
  const total = poll.choices.reduce((sum, one) => sum + (one.count ?? 0), 0);

  function vote(event: FormEvent) {
    event.preventDefault();
    void run(() => browserApi(`/activity_poll/polls/${module}/vote`, { method: "PUT", body: { choice } }), { done: t("activity_poll.voted") });
  }

  return (
    <Card>
      <CardContent component="form" onSubmit={vote}>
        <Typography id={heading} variant="h3" component="h2" sx={{ mb: 2 }}>
          {poll.question}
        </Typography>
        <RadioGroup aria-labelledby={heading} value={choice} onChange={(event) => setChoice(event.target.value)}>
          {poll.choices.map((one) => {
            const count = one.count ?? null;
            return (
              <Box key={one.text} sx={{ py: 0.5 }}>
                <FormControlLabel value={one.text} control={<Radio />} disabled={!poll.votes} label={one.text} />
                {count === null ? null : (
                  <Stack direction="row" spacing={1.5} sx={{ alignItems: "center", pl: 4 }}>
                    <LinearProgress variant="determinate" value={total ? (count / total) * 100 : 0} aria-label={one.text} sx={{ flex: 1, blockSize: 8 }} />
                    <Typography variant="body2" color="text.secondary" sx={{ minInlineSize: "4.5rem", textAlign: "end" }}>
                      {t("activity_poll.votes", { n: count })}
                    </Typography>
                  </Stack>
                )}
              </Box>
            );
          })}
        </RadioGroup>
        {poll.votes ? (
          <Button type="submit" variant="filled" busy={busy} disabled={!choice || choice === poll.mine} sx={{ mt: 2 }}>
            {poll.mine ? t("activity_poll.change") : t("activity_poll.vote")}
          </Button>
        ) : null}
      </CardContent>
    </Card>
  );
}
