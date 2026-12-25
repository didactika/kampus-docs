---
title: Surveys
description: Asking your course several questions, with names or without them, and reading what people answered.
sidebar:
  order: 6
---

<!-- covers: writeSurvey, reviewSurvey -->

Available since 0.1.0.

Use a **survey** to know what people think or need: how a unit went, how many hours they studied, what they would change. Its answers are added up and nobody is graded. For one question with places, use a [choice](/teachers/choices/).

You add it as [any other activity](/teachers/activities/#adding-content), decide in its settings how it is answered, and write its questions in the tab **Questions**.

## With names or without them

A new survey has **anonymous responses**. Nobody can tell who gave each one, not even you or an administrator:

- You see how many people have answered, but not who, and nothing by groups. If answering completes the survey, the progress of the course does show who has done it, never what they answered.
- Until three people have answered, nobody sees the results, because it would be easy to tell what each one said.
- After that, new responses come in together, in groups of three. **Results** and **Responses** say how many are waiting. If each one came in alone, whoever reads the results and the progress of the course on the same day could tell whose it is.
- When the survey closes, by its date or by hand, the one or two that are still waiting come in too, so that no answer is lost. They come in without a third: do not close it by hand to see them sooner, because you could tell whose they are.
- A response cannot be changed once it is sent.

Turn it off if you need to know who says what. People are told which kind of survey it is before they answer. Once somebody has answered you cannot change it, because it is what they were promised: you would have to [start the survey again](/teachers/activities/#starting-an-activity-again), which deletes the responses.

## Writing the questions

In **Questions**, press **Add** and choose what to add. The question opens for you to write it, and the next one goes after it.

| Kind | Use it for |
| --- | --- |
| Options | One answer among several, or all that apply |
| Scale | A step from the lowest to the highest. Each has a value, and the results tell the mean |
| Number | An amount, with a lowest and a highest value if you want |
| Written answer | A sentence, or several lines |
| New section | A step of the survey, with its title: what follows is shown on a page of its own |
| Text without a question | An explanation, with pictures and files |

Choose **It must be answered** for the questions you cannot do without. The buttons of each question move it, duplicate it or delete it. Nothing changes for others until you press **Save**.

![The questions of a survey, one of them open with its options](../../../assets/guides/en/survey-questions.png)

### Asking only some people

In **When it is asked**, choose an answer to a question before it. The question appears only to whoever chose that answer. If you do it in a section, it holds for everything in it.

### Once somebody has answered

You can still reword questions, move them and add others. What you cannot do is delete a question that has answers, or an option that somebody chose.

### Using questions again

The menu **More actions** has two ways:

- **Save as a template** keeps the questions with a name, for this course, its category or the whole campus, depending on what you may do there. In another survey, **Start from a template** adds them.
- **Save to a file** and **Add from a file** take them to another campus.

The files inside the texts do not travel with them.

## Reading the results

The tab **Results** shows, for each question, how many people chose each option, the mean and how the numbers spread, or the written answers. A few different numbers are counted one by one; many, by ranges. In a survey with names you can look at one group.

![The results of a survey, with a bar for each option and the mean of a scale](../../../assets/guides/en/survey-results.png)

The tab **Responses** has them one by one: in a survey with names, by person, with whether each has answered. **Export** gives you all of them in a CSV file.

In the settings you can show the results **to those who have answered**. They see the totals and the means, never the written answers.

## Reminding those who are missing

In **Results** you see how many people have answered. **Send a reminder** notifies the others, and you can do it once a day while the survey is open. In an anonymous survey it works too, and you are not told who they are.

| Permission | What it allows | Default roles |
| --- | --- | --- |
| `activity_survey.questions.manage` | Write the questions | Administrators, Manager, Course creator, Teacher |
| `activity_survey.responses.view` | Read the results and the responses | Administrators, Manager, Course creator, Teacher, Non-editing teacher |
| `activity_survey.responses.manage` | Send reminders and delete responses | Administrators, Manager, Course creator, Teacher |
| `activity_survey.templates.manage` | Keep and delete templates | Administrators, Manager, Course creator, Teacher |
