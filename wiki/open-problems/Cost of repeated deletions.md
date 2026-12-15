---
type: open-problem
summary: "How much information about the training trajectory must be stored to bound the cumulative discrepancy from retraining after a sequence of deletions?"
home: "[[Open problems]]"
prerequisites: []
status: open
review: draft
image: repeated-deletions-divergence
---

> [!open]
> A model trained in stages and then asked to unlearn forget sets one after another: how much information about the training trajectory must be stored and used at deletion time so that the cumulative prediction discrepancy from the model retrained from scratch after each deletion stays within a fixed tolerance, and how does that quantity scale with the number of deletions?

```figure
id: repeated-deletions-divergence
title: Each local deletion amplifies the gap between two training paths
about: A schematic of the question this page asks, drawn from [[Local unlearning on two training orders amplifies their difference exponentially]]: two models trained on the same datasets in different orders start a fixed distance apart, and each gradient-ascent deletion step on the forget set multiplies that distance by the same factor, so the two prediction gaps diverge exponentially. The dashed circle marks the tolerance $\varepsilon$ of [[Retrain equivalence]] around the retrain target: Corollary 1 of the source says that after enough steps at least one of the two paths is outside it, so the two cannot both stay retrain-equivalent. The numbers are invented to show the picture, not measured.
frame: 0 .. 10 | 0 .. 8
text: (1.2, 7.6) | the two paths
line: (0.8, 0.6) (9.4, 0.6) | | grey
line: (0.8, 0.6) (0.8, 6.9) | | grey
curve: 0.8 .. 8.6 | 4.5 + 0.02 * 1.5^((x - 0.8) / 0.86) | the first path | above
curve: 0.8 .. 8.6 | 2.0 - 0.02 * 1.5^((x - 0.8) / 0.86) | the second path | below
circle: (5.1, 3.25) | 0.55 | the tolerance around the retrain target | third dashed
text: (4.2, 6.2) | each deletion step | second
text: (4.2, 5.8) | multiplies the gap | second
```

## The question

No source states this question as a conjecture with a precise form; what follows is the question the sources leave — [[yu2025impossibility]] and [[kurmanji2023unbounded]] — stated so that an answer could be recognized. The setting the sources come closest to fixes a single deletion each: a model trained in stages, each stage fitting its own dataset (the two-stage ridge setting of [[yu2025impossibility]], the four-stage post-training pipeline of its experiments), and then asked to unlearn one forget set by a local unlearning rule (the gradient-ascent, NPO and SimNPO rules of [[yu2025impossibility]], the teacher-student rule of [[kurmanji2023unbounded]]); no source states a sequence of deletions. The question this page asks goes beyond that: a model asked to unlearn forget sets one after another, each deletion a local unlearning rule applied to the model the previous deletion left. It is how much information about the training trajectory must be stored and used at deletion time so that the cumulative prediction discrepancy from retraining — the [[prediction distance]] between the unlearned model and the model retrained from scratch after each deletion, summed or compounded over the sequence — stays within a fixed tolerance, and how that quantity scales with the number of deletions.

What no source gives is a storage–discrepancy trade-off for a sequence of deletions. [[yu2025impossibility]] proves that a path-oblivious local rule cannot keep two training orders retrain-equivalent at once, and measures the same divergence in language models; it says nothing about how much stored information would restore the guarantee. [[kurmanji2023unbounded]] surveys the methods that store information — per-batch updates undone at deletion time, sharded models, retain-set access — and criticises their storage cost, but states no bound. A precise statement of the question this page asks would have to fix three things the sources do not speak to, because each states a single deletion: what "within a fixed tolerance" measures (the [[prediction distance]] on a test set, as in [[Retrain equivalence]], or an application-specific forgetting metric, as in [[kurmanji2023unbounded]]), whether the deletions arrive one at a time or as a batch, and whether the stored information is allowed to grow with the number of deletions.

## What is known

The partial results say that the order of training stages matters, that local unlearning amplifies that order, and that the methods which store trajectory information pay for it in storage.

- In the two-stage ridge setting, [[Local unlearning on two training orders amplifies their difference exponentially]] proves that the same gradient-ascent deletions applied to models trained in opposite orders amplify their initial difference exponentially in the number of steps, so the two cannot both satisfy [[Retrain equivalence]] ([[yu2025impossibility]], Theorem 3.1 and Corollary 1).

![[Local unlearning on two training orders amplifies their difference exponentially]]

The proof is exact for overparameterized linear regression with a [[Two-stage ridge training with a proximal penalty|proximal two-stage objective]]; the bound grows as $(1 + \rho_\star)^{2t}$ in the number of deletion steps $t$, with $\rho_\star$ the Rayleigh quotient of the forget Gram matrix on the initial difference. What it does not say is what stored information would prevent the divergence: the theorem is about what a path-oblivious local rule does, not about what a rule that remembers more could do.

- In LLM post-training, [[Unlearning from staged language-model training is slowest when the forget set was learned last]] measures the recency effect: the model whose safety stage came last unlearns slowest, across learning rates and schedules.

![[Unlearning from staged language-model training is slowest when the forget set was learned last]]

The measurement is on five base models, from two families, and four stage orderings; it is empirical, and the source states no theorem for it.

- And [[Staged training orderings diverge during unlearning and shape the depth of forgetting]] measures that the divergence is not confined to the speed of unlearning: the spread in the degradation of GSM8K accuracy across paths reaches $20\%$, and the depth of forgetting — superficial or across paraphrases — depends on the ordering as well.

![[Staged training orderings diverge during unlearning and shape the depth of forgetting]]

Together the three results say that the training path is a confounding variable for local unlearning: the source of the two LLM results states that the learning path influences both a model's initial state and its subsequent unlearning trajectory, and [[Local unlearning on two training orders amplifies their difference exponentially]] proves, for two-stage ridge regression, that no path-oblivious rule can match a single retrain target for both orders (Corollary 1 of [[yu2025impossibility]]). None of them says what information about the trajectory would have to be stored to bound the cumulative discrepancy.

- The methods that store trajectory information are surveyed in [[kurmanji2023unbounded]], which criticises their cost without bounding it: the method of Graves et al. 2021 stores the index of examples in each batch and the per-batch parameter updates and unlearns by undoing the affected updates, which the survey says requires a lot of storage and can give a poor proxy of the retrained model; sharding trains a model per partition and pays in models; certified methods pay in retain-set access. The survey's own method, SCRUB, stores per-epoch checkpoints for its rewinding variant and gives no guarantees at all (Section 8 of [[kurmanji2023unbounded]]). The survey says the per-batch-update method requires a lot of storage; it reports no measurement of that cost. No source states a storage–discrepancy trade-off for it.

## What a solution would have to show

A solution would have to give the amount of trajectory information that bounds the cumulative discrepancy, as a function of the number of deletions and of the setting. Concretely, from the sources in hand:

- A statement in the setting of [[Local unlearning on two training orders amplifies their difference exponentially]]: given a sequence of forget sets applied one after another, a bound on the cumulative [[prediction distance]] between the unlearned model and the model retrained from scratch after each deletion, in terms of what is stored — per-stage parameters, per-batch updates, retain-set access, or nothing — and of the number of deletions. The theorem gives the per-step amplification for two paths; what such a statement would have to add, and what no source gives, is the compounding over a sequence of deletions and the role of the stored information in stopping it.
- A storage–accuracy trade-off that no source measures: the survey of [[kurmanji2023unbounded]] says the per-batch-update method of Graves et al. 2021 requires a lot of storage and can also give a poor proxy of the model that would have been obtained had those updates not happened; a solution would say when the extra storage buys a bound on the discrepancy and when it does not.
- A measurement that could falsify it: the exponential divergence of the theorem is a function of the number of steps and of the initial difference, so a sequence of small deletions should compound differently from one large one at the same total forget mass; the source's experiments unlearn one dataset at a time and report no compounding over sequences, and this is what a repeated-deletion experiment would have to find.
- What the results above leave out: no source states the question, no source measures a sequence of deletions on the same model, and no source bounds what stored information buys. The recency effect and the depth-of-forgetting results are empirical and confined to the models and orderings their sources ran; the theorem is proved for two-stage ridge regression, not for the staged pipelines the experiments run. The source's own open questions (its Section 5) are different: whether path-induced behaviour can be distinguished from algorithm-induced behaviour, and what role the recency effect plays in RL post-training.

## Approaches tried

- **Prove the obstruction for a local rule.** [[yu2025impossibility]] proves that a path-oblivious local unlearning rule cannot guarantee [[Retrain equivalence]] for two training orders at once, in overparameterized two-stage ridge regression (Theorem 3.1, Corollary 1), and measures the same divergence in LLM post-training across gradient ascent, NPO and SimNPO. It stopped short of the question this page asks: it shows the guarantee is impossible without more information, but does not say what information, stored how much, would restore it.
- **Unlearn without storing the trajectory.** [[kurmanji2023unbounded]] proposes SCRUB, a teacher-student rule that alternates min- and max-steps against a frozen teacher and needs no per-example storage, and evaluates it empirically across three applications. It gives no theoretical guarantees (Section 8), says nothing about sequences of deletions, and its rewinding variant stores per-epoch checkpoints — trajectory information, though not bounded against any discrepancy.
- **Store the trajectory and undo it.** The survey of [[kurmanji2023unbounded]] records the methods that store: per-batch updates undone at deletion time (Graves et al. 2021), sharded models trained per partition (Bourtoule et al. 2021), retain-set access for certified guarantees (Guo et al. 2019; Sekhari et al. 2021; Neel et al. 2021), and training modified to make future unlearning cheap (Thudi et al. 2022; Zhang et al. 2022). Of these the survey says of Graves et al. 2021 alone that undoing the per-batch updates "requires a lot of storage", describes sharding as creating multiple models and the certified methods as providing guarantees under certain assumptions, and criticises the approximation methods for scaling poorly with the size of the training set and the model; none states a bound on the cumulative discrepancy over a sequence of deletions, and none was opened for this page — the survey's descriptions are what this page relies on, and the papers themselves are not cited here.