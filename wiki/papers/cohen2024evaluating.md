---
type: paper
title: "Evaluating the Ripple Effects of Knowledge Editing in Language Models"
authors: [Roi Cohen, Eden Biran, Ori Yoran, Amir Globerson, Mor Geva]
year: 2024
venue: "Transactions of the Association for Computational Linguistics (TACL) 2024"
arxiv: "2307.12976"
summary: "Defines the ripple effects of a factual edit, builds the RippleEdits benchmark of six criteria, and finds that ROME, MEMIT and MEND update the edited fact but fail most ripple-effect queries."
review: draft
---

## What it shows

- Defines the ripple effect of an edit as the set of triples a model must insert, modify or delete to reflect the world state after the edit, and its severity as the number of affected facts; checks facts within two hops of the edit.
- Gives six evaluation criteria: Logical Generalization (symmetric, transitive and other logical constraints of the relation), Compositionality I and II (composing the edited edge with facts about its object or subject), Subject Aliasing, Preservation (keeping other objects of a one-to-many relation), and Relation Specificity (keeping facts about other relations of the subject whose objects are not influenced by the edit).
- Builds RippleEdits from 2,000 Recent, 1,000 Random and 1,000 Popular Wikidata edits across 54 relations, with 18 to 26 test queries per edit on average, and validates a sample of 200 queries as sound and 98.5% grammatical.
- Evaluates MEND, ROME and MEMIT on GPT-2, GPT-J, GPT-Neo and LLaMA, and an in-context editing (ICE) baseline on GPT-Neo, LLaMA and GPT-3; reports that the editing methods have average accuracy 38 to 66 across models and subsets, with Subject Aliasing high (at least 86.8) while Logical Generalization, Compositionality and specificity are much lower and vary widely, for example ROME's Logical Generalization on GPT-J being 53.8 on the Random subset and 5.5 on the Popular subset.
- Reports that average accuracy on the criteria rises with model size for ROME, and that editing popular rather than random entities yields more Logical Generalization errors; a simple in-context editing baseline scores best overall on the benchmark.

## Limits

The benchmark covers the ripple effects of single edits within two hops and 54 relations from Wikidata, and does not test facts distant from the edit or sequences of multiple edits. It uses manually written templates and logical rules per relation with Wikidata as the reference (Section 4.1), and it evaluates factual knowledge rather than commonsense knowledge (Section 3.2). The paper reports that even the best baseline leaves ample room for improvement and does not give a condition that predicts when an edit will propagate.
