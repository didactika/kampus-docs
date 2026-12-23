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
// @package   kampus-widget-motto
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

/** A sentence in large type with a heading over it, both written on the widget while its page is arranged. */

import Card from "@mui/material/Card";
import CardContent from "@mui/material/CardContent";

import { EditableText, requestI18n, type WidgetProps } from "@kampus/web/host";

/** The rows from which the motto has room for its largest type. */
const TALL = 3;

/** The motto, in the language of the reader and in the type its size leaves room for. */
export async function MottoWidget({ settings, size }: WidgetProps) {
  const { t } = await requestI18n();
  return (
    <Card>
      <CardContent sx={{ display: "grid", alignContent: "center", blockSize: "100%", p: 3 }}>
        <EditableText setting="heading" value={settings["heading"]} placeholder={t("widget_motto.heading")} variant="overline" component="p" sx={{ color: "text.secondary" }} />
        <EditableText setting="text" value={settings["text"]} placeholder={t("widget_motto.write")} variant={size.h >= TALL ? "h2" : "h3"} component="p" />
      </CardContent>
    </Card>
  );
}
