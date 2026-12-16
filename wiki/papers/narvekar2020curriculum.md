---
type: paper
title: "Curriculum Learning for Reinforcement Learning Domains: A Framework and Survey"
authors: ["Sanmit Narvekar", "Bei Peng", "Matteo Leonetti", "Jivko Sinapov", "Matthew E. Taylor", "Peter Stone"]
year: 2020
venue: "Journal of Machine Learning Research 21(181):1-50, 2020"
arxiv: "2003.04960"
summary: "A framework and survey of curriculum reinforcement learning: a curriculum is a directed acyclic graph over tasks, and the survey classifies task generation, sequencing and transfer methods and lists open problems."
review: draft
---

## What it shows

- A definition of a curriculum as a directed acyclic graph over a set of tasks, with a mapping from each vertex to the set of transition samples it collects (Definition 2), and the simplifications of it used in the literature: single-task, task-level and sequence curricula (Definitions 3 to 5).
- A classification of curriculum methods in reinforcement learning into three parts — task generation, sequencing and transfer learning — and of sequencing methods into five categories by the assumptions they make about intermediate tasks: sample sequencing, co-learning, reward and initial/terminal state distribution changes, unrestricted methods, and human-in-the-loop generation (Sections 3 and 4).
- The survey's account of what is known: automatic task generation is surveyed in Section 4.1, where the authors state that very little work has been dedicated to formally studying the subproblem in reinforcement learning and that known methods assume the domain is parameterized by a task descriptor; the open questions of Sections 6.1 and 6.5 include fully automated task creation and the lack of theoretical results analyzing when and why curricula are useful.

## Limits

The article is a survey: it states no theorem and reports no new experiment. Its definitions are of the objects of the field rather than of a specific setting, and its open-question sections describe gaps rather than results; the claims this wiki draws from it are about what the literature does and does not contain.