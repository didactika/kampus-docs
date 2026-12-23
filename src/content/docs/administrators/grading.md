---
title: Grading
description: The scales, the letters and the way of showing grades that every course of the campus starts from.
sidebar:
  order: 3.5
---

Available since 0.1.0.

**Administration › Courses › Grading** holds what every course of the campus grades with. A course can define its own in **Grades › Scales and letters**, a page that works in the same way; what is set nearest the course wins. You need `records.manage` in the campus.

![The page of grading, with how grades are shown, their decimals and the scales](../../../assets/guides/en/grading.png)

## How grades are shown

| Setting | What it does |
| --- | --- |
| **How grades are shown** | **Points**, as they are given; **Percentage**, the share of the range of the record; or **Letter**, for which there must be letters: where there are none, the percentage is shown |
| **Decimals of a grade** | How many are shown, 2 unless you change it. Kampus rounds only to show a grade, never to calculate |

Neither changes the grade that is kept, so you can change them in the middle of a course. The menu of each one locks it for the courses, or goes back to the inherited value.

## Scales

A scale grades with words instead of numbers.

1. Choose **Add a scale**.
2. Give it a **Name**, such as "Achievement". It is what teachers read when they choose one.
3. Write its **Items**, one on each line, from the lowest to the highest: "Not yet", "Fair", "Good", "Excellent". There must be at least two, all different.

From then on teachers can choose it when they add a grade record of the type **Scale**.

- **Edit** changes its name or its items. The items change only for the records added from then on: those that already use the scale keep the ones they had, so no grade changes its meaning.
- **Withdraw** stops offering it to new records. The grades already given with it stay as they are.
- A scale that says **Defined above** comes from the platform, or from the campus when you look at it in a course. **Adapt here** makes your own version of it, which applies here and below.

## Letters

Letters say how a percentage reads: A from 90 %, B from 75 %, and so on.

1. Choose **Set the letters**.
2. Write each **Letter** and the percentage it starts **From (%)**. **Add a letter** adds a row, up to twenty.
3. One letter must apply from 0 %, so every grade has one, and no two may start from the same percentage.

They are seen only where grades are shown as letters. **Edit the letters** changes them for everyone at once, since the grade kept is still the number. **Remove** takes yours away, and those of the level above apply again, if there are any.

## In a course

Teachers do the rest in their course: the grade records and categories, how each total adds up, and the grades themselves. See [Grades](/teachers/grades/).
