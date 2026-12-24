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
// @package   kampus-activity-poll
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! Voting: once per person, the result after voting, nothing where an activity is closed, and progress that follows.

use axum::http::{Method, StatusCode};
use kampus_access::Actor;
use serde_json::{Value, json};

use crate::world::{World, world};

/// Creates something through the API as the administrator, and returns its id.
async fn create(w: &World, admin: &str, path: &str, body: Value) -> String {
    let (status, created) = w.call(Method::POST, path, Some(admin), Some(body)).await;
    assert_eq!(status, StatusCode::CREATED, "{path}: {created}");
    created["id"].as_str().unwrap().to_owned()
}

/// A course with a poll and the second person of the campus enrolled as a learner; the course module of the poll and
/// the sessions of both.
async fn course_with_poll(w: &World) -> (String, String, String) {
    let admin = w.session("lea").await;
    let learner = w.session("max").await;
    let categories = format!("/api/v1/courses/campuses/{}/categories", w.campus);
    let category = create(
        w,
        &admin,
        &categories,
        json!({ "name": "Science", "code": "SCI" }),
    )
    .await;
    let course = json!({ "full_name": "Biology", "short_name": "BIO" });
    let course = create(
        w,
        &admin,
        &format!("/api/v1/courses/categories/{category}/courses"),
        course,
    )
    .await;
    let instance = json!({ "method": "manual", "name": "By hand", "role": w.learner });
    let instance = create(
        w,
        &admin,
        &format!("/api/v1/enrol/courses/{course}/enrolment-instances"),
        instance,
    )
    .await;
    let Actor::Principal(max) = w.max else {
        panic!("a person")
    };
    let people = json!({ "accounts": [max] });
    let enrolments = format!("/api/v1/enrol/enrolment-instances/{instance}/enrolments");
    let (status, enrolled) = w
        .call(Method::POST, &enrolments, Some(&admin), Some(people))
        .await;
    assert_eq!(status, StatusCode::OK, "{enrolled}");
    let (_, sections) = w
        .call(
            Method::GET,
            &format!("/api/v1/courses/courses/{course}/sections"),
            Some(&admin),
            None,
        )
        .await;
    let section = sections[0]["id"].as_str().unwrap();
    let poll = json!({
        "type": "activity_poll",
        "title": "The next excursion",
        "settings": { "question": "Where to?", "options": "The coast\nThe museum\n\nThe coast" }
    });
    let poll = create(
        w,
        &admin,
        &format!("/api/v1/activities/sections/{section}/course-modules"),
        poll,
    )
    .await;
    w.publish(&admin, &course).await;
    (poll, admin, learner)
}

#[tokio::test]
async fn a_person_votes_once_and_then_sees_the_result() {
    let w = world().await;
    let (poll, admin, learner) = course_with_poll(&w).await;
    let path = format!("/api/v1/activity_poll/polls/{poll}");
    let (status, before) = w.call(Method::GET, &path, Some(&learner), None).await;
    assert_eq!(status, StatusCode::OK, "{before}");
    assert_eq!(
        before["choices"],
        json!([{ "text": "The coast", "count": null }, { "text": "The museum", "count": null }])
    );

    let vote = format!("{path}/vote");
    for choice in ["The coast", "The museum"] {
        let (status, voted) = w
            .call(
                Method::PUT,
                &vote,
                Some(&learner),
                Some(json!({ "choice": choice })),
            )
            .await;
        assert_eq!(status, StatusCode::OK, "{voted}");
        assert_eq!(voted["mine"], choice);
    }
    let (_, result) = w.call(Method::GET, &path, Some(&admin), None).await;
    assert_eq!(result["choices"][0]["count"], 0);
    assert_eq!(
        result["choices"][1]["count"], 1,
        "a new vote takes the place of the last"
    );

    let (status, unknown) = w
        .call(
            Method::PUT,
            &vote,
            Some(&learner),
            Some(json!({ "choice": "The moon" })),
        )
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(unknown["code"], "activity_poll.choice_unknown");
    let (visitor, _) = w
        .call(Method::PUT, &vote, None, Some(json!({ "choice": "The coast" })))
        .await;
    assert_eq!(visitor, StatusCode::NOT_FOUND, "only who enters the course");
    w.drop().await;
}

#[tokio::test]
async fn nobody_votes_where_they_may_not_enter_yet() {
    let w = world().await;
    let (poll, admin, learner) = course_with_poll(&w).await;
    let later = json!({ "tree": { "operator": "leaf", "kind": "activities.date", "params": { "opens_at": "2999-01-01T00:00:00Z" } } });
    let (status, set) = w
        .call(
            Method::PUT,
            &format!("/api/v1/activities/course-modules/{poll}/conditions"),
            Some(&admin),
            Some(later),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{set}");
    let vote = format!("/api/v1/activity_poll/polls/{poll}/vote");
    let (status, _) = w
        .call(
            Method::PUT,
            &vote,
            Some(&learner),
            Some(json!({ "choice": "The coast" })),
        )
        .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    w.drop().await;
}

#[tokio::test]
async fn a_vote_completes_the_poll_that_asks_for_it() {
    let w = world().await;
    let (poll, admin, learner) = course_with_poll(&w).await;
    let rules = format!("/api/v1/progress/course-modules/{poll}/rules");
    let (status, set) = w
        .call(
            Method::PUT,
            &rules,
            Some(&admin),
            Some(json!({ "kinds": ["submit"] })),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{set}");
    let vote = format!("/api/v1/activity_poll/polls/{poll}/vote");
    w.call(
        Method::PUT,
        &vote,
        Some(&learner),
        Some(json!({ "choice": "The coast" })),
    )
    .await;
    let (_, state) = w
        .call(
            Method::POST,
            &format!("/api/v1/progress/course-modules/{poll}/views"),
            Some(&learner),
            None,
        )
        .await;
    assert_eq!(state["state"], "done", "{state}");
    w.drop().await;
}
