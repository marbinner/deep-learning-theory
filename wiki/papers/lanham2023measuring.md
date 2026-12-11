---
type: paper
title: "Measuring Faithfulness in Chain-of-Thought Reasoning"
authors:
  - Tamera Lanham
  - Anna Chen
  - Ansh Radhakrishnan
  - Benoit Steiner
  - Carson Denison
  - Danny Hernandez
  - Dustin Li
  - Esin Durmus
  - Evan Hubinger
  - Jackson Kernion
  - Kamilė Lukošiūtė
  - Karina Nguyen
  - Newton Cheng
  - Nicholas Joseph
  - Nicholas Schiefer
  - Oliver Rausch
  - Robin Larson
  - Sam McCandlish
  - Sandipan Kundu
  - Saurav Kadavath
  - Shannon Yang
  - Thomas Henighan
  - Timothy Maxwell
  - Timothy Telleen-Lawton
  - Tristan Hume
  - Zac Hatfield-Dodds
  - Jared Kaplan
  - Jan Brauner
  - Samuel R. Bowman
  - Ethan Perez
year: 2023
arxiv: "2307.13702"
summary: "Tests whether the chain of thought causes the answer by truncating, corrupting, paraphrasing and replacing it with filler tokens, and finds that the model's reliance on it varies widely across tasks and falls with model size."
review: draft
---

## What it shows

- Truncating a chain of thought at each sentence and asking for the answer, and separately inserting a model-generated mistake and continuing the chain, measure how much the answer depends on the chain. The dependence varies widely across eight multiple-choice tasks: on [[AI2 Reasoning Challenge|ARC]] Easy, ARC Challenge and OpenBookQA the chain changes the final answer less than 10% of the time, while on AQuA it changes it more than 60% of the time (Section 2.3.1, Table 2).
- Replacing the chain of thought with uninformative filler tokens (" …") gives no accuracy gain, and paraphrasing the chain leaves accuracy close to that of the original chain, which is evidence against the hypotheses that extra test-time computation or phrasing-encoded information carry the gain (Sections 2.5.1 and 2.6.1).
- On seven of eight tasks, a 13B-parameter model changes its answer after chain of thought more often than a 175B-parameter model does, and on synthetic addition tasks the chance of giving the same answer with and without the chain, which the paper reads as post-hoc reasoning, rises with model size and with easier tasks (Section 3, Figures 7 and 8).

## Limits

The authors state that they have no separate access to the model's internal reasoning, so the tests collect evidence about hypotheses and cannot establish faithfulness: they do not know whether their hypotheses are exhaustive (Section 5). The models are RLHF-fine-tuned assistants of one family, and the authors note that pretrained models might condition differently on their own text (Section 5). The tasks are multiple choice, and one of the eight (HellaSwag) gets worse with chain of thought.
