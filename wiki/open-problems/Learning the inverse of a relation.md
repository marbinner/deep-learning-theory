---
type: open-problem
summary: "Which patterns of exposure let a language model infer an unseen inverse fact after observing only the forward statement for that pair?"
home: "[[Open problems]]"
prerequisites: ["[[Reversal curse]]"]
status: open
review: draft
---

> [!open]
> For a relation that a language model is shown only in the forward direction — "A is B" and never "B is A" — which patterns of exposure decide whether the model infers the unseen inverse "B is A", and under no pattern does it?

## The question

No source states this question as a conjecture, so there is no conjecture note to embed and the question is stated here in words. It is the question the hub [[Open problems]] plans under "Factual knowledge and editing", next to [[Calibrating rare factual predictions]] and [[Separating ignorance from retrieval failure]]. What the sources give are measurements of one pattern of exposure — every fact in one direction, as the corpora of [[berglund2023reversal]] and [[allen2023physics]] are written — and its failure, the [[Reversal curse]]; the closest any source comes to the question is the future-work list of [[berglund2023reversal]], which asks whether the failure reaches other types of relation but not what exposure would make a model reverse. No source states which of the conditions below are missing, so the list is this page's own framing of what the sources leave for a statement to settle:

1. **The relation.** The tests run on identity-like facts (the name-description facts of [[berglund2023reversal]] Experiment 1, the instructions of Experiment 3), a parent relation (Experiment 2), arbitrary one-to-one relations between entities (the symbolic tasks of [[golovneva2024reverse]] and [[zhu2024reversal]], the relation pairs of [[wang2026reversal]]) and between an entity and its attribute values ([[allen2023physics]]), with entities written as surface strings. [[berglund2023reversal]] name logical implication, spatial relations and `n`-place relations as untested; a statement about "a relation" must say which kind, and whether the inverse is a different string ("B is A") or a different predicate ("is the child of").
2. **The exposure.** "Observed only the forward statement" leaves open how many statements there are, in how many paraphrases, from which distribution, and at what scale: the finetuning experiments of [[berglund2023reversal]] hold 30 facts, the pretraining experiments of [[allen2023physics]] hold 100k individuals (six biographical sentences each), and [[golovneva2024reverse]] argue that under Zipf's law many facts are mentioned rarely or only once, so that even internet-scale training leaves the failure. A pattern of exposure is a named distribution over which pairs appear in which order; no source names one.
3. **The success criterion.** The measurements report exact-match accuracy or a likelihood comparison against a random baseline; none says what accuracy counts as inferring the inverse, and none states the chance level it is measured against beyond "random".

```figure
id: inverse-of-a-relation-exposure
title: A fact seen in one direction leaves its inverse unseen
about: A schematic of the question this page asks, drawn from the setup of Experiment 1 of [[berglund2023reversal]] and of [[zhu2024reversal]]: a pair of entities is written in the training data as a forward statement in one direction, the inverse statement for that pair is absent from the data, and the model is tested on the inverse. The right panel is the pattern that removes the failure: the pair written in both directions, as in reverse training ([[golovneva2024reverse]]). [[berglund2023reversal]] tried an auxiliary both-orders subset and it did not remove the failure.
frame: 0 .. 16 | 0 .. 6.2
text: (3.9, 5.7) | one direction seen | center
text: (12.1, 5.7) | both directions seen | center
box: (0.6, 3.9) (3.4, 5.0) | "A is B"
box: (4.4, 3.9) (7.2, 5.0) | "B is A"
arrow: (0.6, 3.3) (3.4, 3.3) | trained on | above
text: (5.8, 3.3) | absent from training | center grey
box: (8.8, 3.9) (11.6, 5.0) | "A is B"
box: (12.6, 3.9) (15.4, 5.0) | "B is A"
arrow: (8.8, 3.3) (11.6, 3.3) | | grey
arrow: (12.6, 3.3) (15.4, 3.3) | | grey
```

## What is known

What is known is that the one pattern the two negative-result sources test — facts written in one direction — fails, in finetuning and in pretraining, at every model size they measure, that the failure is proved to arise in two small models trained by next-token prediction, and that two interventions remove it: writing the pair in both directions, and showing the pair in the context window. None of the results says which patterns of exposure succeed; each names one that fails or one that works. The page [[Reversal curse]] holds the phenomenon and its explanations; this page holds the question the patterns raise.

**The failure, measured.** GPT-3 base models finetuned on 30 fictitious facts of the form "name is description", each paraphrased 30 times and presented in one order, answer the reverse question at chance:

![[Language models trained on A is B fail to answer B is A]]

The same ordering effect reaches pretrained models on real facts:

![[GPT-4 identifies a celebrity's parent but not the celebrity's child]]

and reaches the instruction-tuning stage:

![[Instruction-tuned Llama models fail to reverse question-answer instructions]]

A pretraining experiment from scratch shows the same at the level of the corpus rather than the finetuning set: on synthetic biographies whose facts always appear in one order, inverse search stays at chance at every model size and with every augmentation the paper tries:

![[Synthetic pretraining on one order leaves inverse search at chance]]

**The failure is a failure of learning, not of inference.** When the fact is placed in the context window instead of the weights, almost every GPT-3 size tested reverses it at near-perfect accuracy (96.67 or 100; the 350M model is at 96.67 on DescriptionToName):

![[GPT-3 reverses a fact it is shown in context but not one in its weights]]

So the pattern of exposure is not the whole story: [[berglund2023reversal]] state that the curse does not apply to in-context learning, and the same family of models that cannot carry a fact from its weights to the inverse direction can carry it from the context (the paper does not say the very model that fails in its finetuning experiments is the one tested in-context).

**The failure, proved in two small models.** In the bilinear next-token model, gradient flow on a training set that holds every pair in both directions but one — $(x_1, y_1)$ forward only — keeps the reversal loss of the unseen pair above a power of the falling training loss:

![[A one-layer transformer trained by gradient descent develops asymmetric weights under the reversal curse]]

In a one-layer transformer without positional encoding trained by SGD on three-token sentences, the training direction is learned to near probability one while the unseen reversed test direction stays at most $1/M$ over a vocabulary of size $M$:

![[Transformers trained by next-token prediction cannot learn reversal in a one-token-per-entity model]]

Both results are about the mechanism the papers name — the asymmetry of the trained weights: training on $(x, y)$ raises the logit of $y$ given $x$ and not the reverse. The bilinear theorem holds for one pair left out of an otherwise symmetric training set; the one-layer theorem holds for a training set in which every test entity is seen in only one of the two directions. What they leave open is exactly the question's shape: they prove that these patterns of exposure fail in small models, not which patterns succeed in trained ones. The chain-of-thought theorem of [[zhu2024reversal]] (Theorem 4) shows that a two-step inference trained from separately trained steps is also blocked, by what the paper calls intransitivity of the trained weights.

**One pattern that works.** Writing every sentence in a second, reversed form alongside the forward one — reversing the word order of the sentence while keeping the words inside an entity in their order — removes the failure on a symbolic task and lifts reverse accuracy in finetuning from 0% to near 100%:

![[Reversing the order of facts in training removes the reversal curse]]

This is the only change to the training data that the sources measure to remove the failure; the in-context result changes what the model is given at test time, not what it is trained on. It works by adding the inverse statements to the exposure — which is what the question asks about, but as one data point and not as a characterization: the paper's own results show word-level reversal failing at five-word entities, so even among patterns that add the inverse, the form of the addition matters.

## What a solution would have to show

No source states the question, so nothing below is a claim of a source; it is what the results above leave for a statement to settle. A solution would have to give one of the following, for a named class of relations and a named training procedure:

1. **A characterization of the patterns that work.** A property of the exposure distribution — stated in terms no source currently names — that decides, for a model trained by next-token prediction, whether the inverse of a held-out forward pair is inferred above chance. The property must separate the patterns the sources already distinguish: every fact in one direction (fails: [[berglund2023reversal]], [[allen2023physics]]), every fact in both directions (the comparison rows of [[allen2023physics]], which write the corpus with the attributes in reverse order — a comparison the paper calls no longer inverse knowledge search — and the reversed sentences of [[golovneva2024reverse]]), and the mixed cases of [[zhu2024reversal]]: the bilinear theorems, in which every pair but one is in both directions and the held-out pair still fails, and the one-layer theorem, in which every test entity is seen in only one of the two directions and its held-out pairs fail too. A single threshold — a fraction of pairs seen in both directions, a minimum count per pair — would be a candidate; none is on offer.
2. **A proof that no pattern of this kind works.** A construction, in a model at least as expressive as the bilinear model of [[A one-layer transformer trained by gradient descent develops asymmetric weights under the reversal curse]], of an exposure distribution under which the inverse of a held-out pair is not inferred, together with an argument that the failures of the measured models are instances of it. The theorems of [[zhu2024reversal]] prove part of this for their models already: the bilinear theorem's held-out pair fails even though every other training pair is seen in both directions, and the one-layer theorem's setting leaves every test entity in one direction only, with its held-out pairs failing too. What they do not cover is the corpus case, in which no pair is seen in the reverse direction unless the corpus happens to write it so, and models of more than one layer.
3. **An explanation of the gap between weights and context.** An account of why the fact shown in the context window is reversed at near-perfect accuracy ([[GPT-3 reverses a fact it is shown in context but not one in its weights]]) while the fact learned into the weights from the same surface form is not, in terms of the exposure: what the weights retain from one-directional exposure, and what the context supplies that the weights lack.

Each of the three must say what "above chance" means for the relation it names: the measurements of [[berglund2023reversal]] compare against random names from the finetuning set, and the theorem of [[Transformers trained by next-token prediction cannot learn reversal in a one-token-per-entity model]] against $1/M$; a characterization that does not fix its own baseline does not decide anything.

## Approaches tried

- **More exposure of the same pattern** ([[berglund2023reversal]], Experiment 1 and its ablations). A hyperparameter sweep over GPT-3-350M, a ten-times-larger dataset (3000 to 40,000 documents), prompt tuning of Llama-7b, and auxiliary examples of both orders added to the finetuning set: none lifts reverse accuracy above chance. The paper itself lists finetuning rather than realistic pretraining, and synthetic data, as limitations of Experiment 1.
- **Reverse training** ([[golovneva2024reverse]]). Training on each sentence in a reversed form — token, word, entity-preserving or random-segment — so that every fact is seen in both directions. It went as far as removing the failure on a symbolic task and lifting reverse finetuning accuracy from 0% to near 100% at 7B parameters, with the limit that word-level reversal fails at five-word entities; the pretraining experiments run at 1.4B, and on standard benchmarks the reverse-trained model is 1.3 points above the data-matched standard model and 0.6 points below the compute-matched one, which saw twice the tokens.
- **Concept-level prediction** ([[wang2026reversal]]). Predicting at the level of concepts rather than surface tokens — a JEPA design with in-batch contrastive learning — breaks the failure without data augmentation, on the paper's own tasks, with the authors' own caveat that the design relies on human scaffolding tailored to the reversal task. It changes the model and the objective rather than the data, and on the paper's own tasks the failure does not appear.