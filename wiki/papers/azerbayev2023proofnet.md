---
type: paper
title: "ProofNet: Autoformalizing and Formally Proving Undergraduate-Level Mathematics"
authors: [Zhangir Azerbayev, Bartosz Piotrowski, Hailey Schoelkopf, Edward W. Ayers, Dragomir Radev, Jeremy Avigad]
year: 2023
venue: "arXiv preprint"
arxiv: "2302.12433"
summary: "Introduces ProofNet, a benchmark of 371 undergraduate-mathematics problems in natural language and Lean 3, and baseline autoformalization results with in-context learning, prompt retrieval and distilled backtranslation."
review: draft
---

## What it shows

- Introduces ProofNet, a benchmark of 371 examples, each a formal theorem statement in Lean 3 with its natural language statement and a natural language proof, drawn primarily from exercises in undergraduate pure mathematics textbooks and covering real and complex analysis, linear algebra, abstract algebra and topology (Abstract, Section 2).
- States the tasks the parallel data supports: formal theorem proving, informal theorem proving, autoformalization and informalization of statements, and autoformalization of proofs (Section 2, "Supported Tasks").
- Reports in-context-learning baselines for statement autoformalization and informalization with Code-davinci-002, proofGPT-1.3B and proofGPT-6.7B, scored, for formalization, by typecheck rate, BLEU and human-judged accuracy and, for informalization, by compile rate, BLEU and human-judged accuracy, and reports that prompt retrieval over 90,530 mathlib statements and distilled backtranslation improve autoformalization above the in-context baseline (Section 4, Section 5, Table 3).
- Trains and open-sources the proofGPT language models at 1.3 and 6.7 billion parameters, decoder-only causal language models initialized with weights from a development version of the Pythia suite rather than the open-sourced Pythia weights (Section 3, footnote 3) and fine-tuned on the proof-pile, a corpus of mathematical text whose composition Table 1 details; the Introduction describes the proof-pile as an 8-billion-token dataset (Section 1), while the components Table 1 lists sum to about 5.3 billion tokens (Section 3, Table 1).

## Limits

- The paper is an arXiv preprint; the arXiv record carries no journal reference.
- Correctness of autoformalizations is judged by a human expert, not by a checker: there is no general way to automatically verify that two Lean statements that are not definitionally equal have the same mathematical content (Section 4.1.1).
- The paper evaluates statement autoformalization and informalization only; it leaves formal theorem proving and proof autoformalization to future work (Section 4).
- The paper finds BLEU a poor guide to formalization performance: prompt retrieval increases Code-davinci-002 formalization accuracy but decreases BLEU by over 10 points (Section 5.2).
