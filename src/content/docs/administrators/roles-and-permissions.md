---
title: Roles and permissions
description: The default roles of a campus, what each may do, and how overrides, freezing and "view as" work.
sidebar:
  order: 2
---

<!-- covers: grantRole, overridePermission, defineRole, viewAsRole -->

Available since 0.1.0.

**Administration › People › Roles and permissions** is a table with every permission and what each role gives it. Open a role to see who holds it and to change it. **Check access** says whether a person may do something, and why.

Everything a person may do in Kampus is decided by the roles they hold and where they hold them. A role is held in a **scope**: the platform, a campus, a category, a course, a section or an activity. A role held in a scope applies there and in everything below it.

## Default roles

Every new campus gets these roles, each made from a template of the same name. You can change any of them, and bring it back to its template at any time; Kampus shows what differs from the template before you reset it.

| Role | Access permissions by default |
| --- | --- |
| Platform administrator | All |
| Campus administrator | All |
| Manager | Grant and remove roles, change overrides (not risky ones), view as, review |
| Course creator | None of the access permissions |
| Teacher | Grant roles, view as, review |
| Non-editing teacher | Review |
| Section leader | Grant roles, review |
| Learner, Mentor, Authenticated user | None of the access permissions |
| Guest | None, and never a write or a risky permission |

Visitors who are not signed in read with the **Guest** role of the campus.

When a new part of Kampus is installed on a running site, the roles that already exist get its permissions with the values their template gives them; the values you changed stay as they are.

## Creating and changing a role

With `access.role.manage` you make the roles your campus needs. In **Administration › People › Roles and permissions**, press **Create a role** and choose:

- **Name**: what people read, the same in every language. The default roles are translated to the language of each reader until you give them a name of your own.
- **Based on**: the role whose template gives the new one its permissions. Whoever may give that role may give the new one too.
- **Assigned in**: the places where a person may be given the role, such as categories or courses.

The page of the new role opens. There you change its permissions and, in **Use of the role**, its name, where it is assigned and which roles it may assign, change or see a place as. What you change waits in a bar at the foot until you save it, all at once. If somebody else saved the same role meanwhile, Kampus shows you the role as it is now, so neither of you overwrites the other.

![The page of the role of teacher, with its name, where it is assigned and the roles it may assign](../../../assets/guides/en/role.png)

**Compare with its template** lists the permissions that differ, with the value of each side. **Use the values of the template** gives the role those values; its name, its places and the roles it may deal with stay as they are.

**Delete the role** is offered for the roles you created. A role that somebody holds, or that a course uses to enrol people or to approve them, cannot be deleted: take it back, or change it in the course, first. The default roles cannot be deleted.

## Giving a role for a time

The **Roles** tab says who was given a role in a place. That of a category is in its page, in **Administration › Courses**; that of a course is in the course, in **More › Roles and permissions**. Press **Give a role here**, choose the person and the role and, if you want, **From** and **Until**: the role counts only between those days and ends by itself. To change the period of a role somebody already holds, give it again with the new one.

A role that comes from an enrolment or a group is shown there too, and is taken away where it came from.

## The access permissions

| Permission | What it allows | Lowest scope |
| --- | --- | --- |
| `access.grant.create` | Give a role to a person | Section |
| `access.grant.delete` | Remove a role from a person | Section |
| `access.override.update` | Change a role's value in a scope | Activity |
| `access.override.risky` | Change a risky permission in a scope | Activity |
| `access.role.manage` | Create, change and reset roles | Campus |
| `access.scope.freeze` | Freeze and unfreeze a scope | Activity |
| `access.view_as` | See a scope as another role | Activity |
| `access.review` | Read who holds which roles and why a check is decided | Activity |

Other parts of Kampus declare their own permissions; they appear here as they become available.

## How a check is decided

1. The roles the person holds in the scope and its ancestors count, as long as the grant is active.
2. For each role, the value is the nearest **override** from the scope up to the campus; without one, the role's own value applies.
3. Any **forbid** refuses. Otherwise, one **allow** is enough.

Every decision can be explained: Kampus lists the roles considered, the value of each and the scope it came from.

## Allowances

A role may only give, override or view as the roles it is **allowed** to. For example, a teacher may give the learner role but not the manager role. Allowances are set per role.

## Safety rules

- A campus always keeps at least one person who can manage it: Kampus refuses a change that would leave it without one.
- In a **frozen** scope nothing can be changed, only read.
- Suspended accounts lose every permission until they are restored.
- Every change to a role, grant or override is recorded with who made it and when.

## Requiring a second factor

With `access.role.manage` you can make a role require a second factor. Everyone who holds that role must then give one at every sign-in, and people without a factor set up an authenticator app during their next sign-in: tell them to have one at hand. They cannot remove their last factor while they hold the role. The campus can also require a second factor from everyone.

## View as

With `access.view_as`, which administrators, managers and teachers have, you see a category or a course exactly as another role sees it, for example as a learner. You can only choose the roles yours is [allowed](#allowances) to view as.

- To see a category, open it in **Administration › Courses** and press **View as**.
- To see a course, open it and choose **More › View as**, or choose **View the course with the role of** someone in its participants. See [viewing as a learner](/teachers/people-and-rules/#viewing-as-a-learner).

Choose the role and press **View**. If you signed in more than 15 minutes ago, you write your password first. From then on:

- a bar at the top of every page says what you are viewing, as which role and until when;
- you can only read: anything that would change something is refused;
- it counts for that category or course and everything in it. If you go to another part of the campus, the view ends;
- it ends when you press **Leave the view**, when you sign out, or after an hour.

You see what **anybody** with that role sees, never the data of a particular person. If the role is not let into the course, the bar says so. Your other browsers keep showing the campus with your own roles, and API tokens never view as another role. The start and the end are written in the audit log.
