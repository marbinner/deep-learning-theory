---
type: concept
summary: "How the loss of a student scales with the compute given to it and to its teacher, and when distillation beats supervised learning."
home: "[[Scale and emergence]]"
prerequisites: ["[[Knowledge distillation]]", "[[Neural scaling laws]]"]
frameworks: []
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> The cross-entropy of a distilled student is predicted by a fitted law — a broken power law in the teacher's cross-entropy times a power law in the student's size and distillation tokens — and the law says that supervised pretraining wins once the student is given enough compute, and that the teacher's size acts on the student only through the teacher's own loss.

**Distillation scaling laws** extend the [[Neural scaling laws|scaling laws of neural language models]] from a model trained on data to a model distilled from a teacher, and turn the choice between the two into a calculation. [[busbridge2025distillationlaws]] fitted such a law for transformer language models on the English subset of C4, with students and teachers from 143 million to 12.6 billion parameters, and used it to answer three questions: what the student's loss is as a function of the student's size, its distillation tokens and the teacher's loss; whether a stronger teacher always gives a better student (it does not: there is a capacity gap); and when distillation is worth its compute at all (for producing the single best student of a size, the paper finds supervised learning generally preferable once the teacher's own training cost is counted). The page sits under [[Scale and emergence]] because it is the scaling-law question asked of [[Knowledge distillation|knowledge distillation]]; the distillation procedure itself is defined on [[Knowledge distillation (definition)]].

## Intuition

Three observations shape the picture.

- **The teacher acts through its loss.** A teacher of any size or training budget influences the student only through the cross-entropy the teacher itself reaches: students distilled from teachers of very different compute fall onto one curve when plotted against the teacher's cross-entropy. The teacher's contribution to the student is its own loss, not its size or its training tokens.
- **A stronger teacher is not always better.** As the teacher improves, the student's loss first falls and then rises: past a point the student can no longer learn from the teacher's outputs, because the teacher's function is beyond what the student can represent or optimize — the capacity gap. The law's capacity-gap behavior follows from a transition at the ratio $L_{\mathrm{T}}/\widetilde{L}_{\mathrm{S}}=d_1$ of the teacher's to the supervised student's cross-entropy, which the paper interprets as a measure of the relative learning abilities of the two models on a reference task.
- **Distillation buys speed, not a better endpoint.** For a modest budget, distillation reaches a lower loss than training the student of the same size from data; given enough tokens or compute, supervised training of the student matches the best distillation, because supervised learning is not limited by the teacher's signal. Distillation is therefore a way to reach a given loss with less student compute, and the paper's compute analysis says when that is worth the teacher's cost.

## The smallest model that shows it

The capacity gap, the U-shape of the student's loss in the teacher's capability, is proved, in a kernel-regression setting, for norm-constrained least-squares fits in function space: a target in a Hilbert space, and a teacher and a student that are the norm-constrained least-squares fits to the target and to the teacher in finite-dimensional subspaces spanned by the first $m$ and the first $n$ basis functions, trained on infinitely many samples. The student's error falls as the teacher's capacity $m$ grows up to the student's capacity $n$, and rises beyond it: the teacher's extra basis functions are ones the student cannot reach, and fitting them scales the student's fit down. The paper offers this, with its two-hidden-layer-MLP counterpart, "to the best of our knowledge", as the first controlled demonstrations of the capacity gap. What the setting leaves out, as far as the paper says, is finite data: the analysis is entirely in function space.

## Formal statement

The law itself, its fit and its setting:

![[The distilled student's cross-entropy follows a fitted law in the teacher's loss and the student's size]]

The three properties the paper reports of the distilled runs:

![[The teacher's size and training tokens enter distillation only through the teacher's own cross-entropy]]

![[Making the teacher stronger eventually makes the distilled student worse]]

![[A stronger teacher raises the student's error once its capacity exceeds the student's]]

And the compute comparison that decides between distillation and supervised pretraining:

![[Given a teacher, the best teacher cross-entropy falls with student size until the student matches it]]

![[Supervised pretraining matches the best distillation given enough student compute]]

## Evidence and limits

The evidence is a proposed functional form fitted to runs, not a derivation from first principles; the coefficients are specific to this architecture and dataset. Its ingredients and limits:

- **One setting.** Transformer language models on the English subset of C4, pure distillation ($\lambda=1$, no hard-label term; a $10^{-4}$ Z-loss is used for stability) at temperature one, students and teachers of 143 million to 12.6 billion parameters, a few billion to 512 billion tokens; the teacher is trained on a different split of the data from the student's. The paper's Appendix A lists the same-distribution design as a limitation: the common workflow of distilling a teacher trained on another group's data is outside it.
- **Coefficients specific to the setting.** The functional form is not derived from first principles, and the coefficients are fitted to this architecture and dataset; the paper says they need not carry to other settings.
- **What is not covered.** Sequence-level distillation ("hard" distillation) and other objectives are outside the study. The kernel-regression proof of the capacity gap assumes infinite data and works in function space, and its extension to neural networks is an argument, not a theorem.
- **No disagreement on record.** The finding that enough tokens or compute make supervised learning win appears to contradict the patient-teacher finding of Beyer et al. (2022), but [[busbridge2025distillationlaws]] says it does not: Beyer et al. had no supervised baseline with access to both the large pretraining set and the target dataset, so they could not see where supervised learning becomes preferred, while this paper's supervised arm is a fitted scaling law (its Sections 5.1 and D.1).
- **No theory yet.** Why the exponents of the law have the values they do, and why the break sits where it does, are not answered; the capacity gap has no first-principles account for transformers.

## Relation to other ideas

- [[Neural scaling laws]]: the parent phenomenon. The distillation law adds the teacher's loss as an input, and takes the supervised law's $\widetilde{L}_{\mathrm{S}}$ — the cross-entropy the student would reach supervised — as one of its own terms; the paper's comparisons are distillation's $L_{\mathrm{S}}$ against that $\widetilde{L}_{\mathrm{S}}$.
- [[Knowledge distillation]]: the procedure whose loss the law predicts; [[Knowledge distillation (definition)]] defines it, and this page says how its outcome scales.
- [[Theory of neural scaling laws]]: the explanations of exponents for models trained on data. Distillation asks the same question of a model trained on a teacher's outputs, and no theory there covers it yet.
- [[hinton2014distilling]] introduced distillation, which the law studies; [[stanton2021does]] raised the fidelity question, which the paper studies separately through calibration with respect to the teacher and the data (Appendix E.8), although the scaling law's cross-entropies are measured under the data, not against the teacher (footnote 3, Section 4.2).
