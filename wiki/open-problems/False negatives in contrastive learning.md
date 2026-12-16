---
type: open-problem
summary: "How does overlap between latent classes determine the batch size at which adding more negative pairs starts to hurt transfer?"
home: "[[Open problems]]"
prerequisites: ["[[Contrastive learning theory]]", "[[InfoNCE loss]]", "[[Critical batch size]]"]
status: open
review: draft
---

> [!open]
> Contrastive learning draws its negatives from the batch, so a fraction of them shares the anchor's class: the more classes overlap and the larger the batch, the more of the negatives are false. No source states, for a class overlap that a practitioner could measure, the batch size at which adding more negatives starts to lower the transfer accuracy of the representation; each paper in hand states one side of it — a bound in which the number of negatives enters a coefficient that grows with it, a limit in which the hardest negatives dominate, a loss that removes them — and none gives the threshold as a function of the overlap.

## The question

No paper states this question as a conjecture with a precise form, so what follows is the question the four sources in hand leave, stated so that an answer could be recognized. The classification of what each says below is the wiki's reading of the four; the facts it rests on are cited. The closest is [[saunshi2019theoretical]], which shows that with $k$ negatives drawn from the data distribution the coefficient of the intraclass deviation in its bound on the supervised loss grows with $k$ and is about $k$ over the number of classes when $k$ is small, and then says that when the class distribution is close to uniform and $k$ is of the order of the number of classes, frequent class collisions can prevent the algorithm from learning the representation optimal for the supervised problem. That is a mechanism and an order of magnitude, not a threshold — the wiki's classification of it: the source's own claim that accuracy falls past a point is an experiment on CIFAR-100 and Wiki-3029 without a class-overlap measurement, and its examples of the harm are illustrative (Appendix C). [[chuang2020debiased]] removes the false negatives from the objective and bounds the supervised loss by the debiased loss, but says nothing about when the correction stops being worth it; [[robinson2021contrastive]] takes the limit of hardest negatives and measures that a large concentration parameter does not always help, again without a threshold; [[yeh2022decoupled]] shows that the batch size enters the gradient of the InfoNCE loss through one multiplier and removes it, which changes the question rather than answering it.

A precise statement would have to fix four things none of the four gives — the last of them the wiki's own reading of why the four leave the question open. What the overlap is: the probability that a negative drawn from the data distribution shares the anchor's class, as in [[Uniform latent class distribution]], or a class-similarity matrix of which that is one summary. What counts as a negative: every other view of the batch, as in the SimCLR loss of [[yeh2022decoupled]], or the number of draws from the marginal of the positive distribution that one anchor carries, as in [[saunshi2019theoretical]]. What "hurt" measures: the supervised loss of a linear classifier on the representation, as in the bounds, or the transfer accuracy after fine-tuning, as in the experiments. And at which batch size the overlap is held fixed, since in a contrastive batch the number of negatives and the fraction of same-class negatives move together as the number of classes is fixed: a larger batch holds more of each, and the two effects have different signs in the results in hand. No source states that last movement; it is the wiki's argument for why the batch size has to be named.

## What is known

The four sources, as the wiki reads them, agree that same-class negatives are a real cost and disagree about what to do about it; none gives the batch size at which the cost overtakes the benefit of more negatives. The agreement is the wiki's summary of the four statements below, not a claim any of them makes about the others.

- [[saunshi2019theoretical]] proves that the coefficient of the intraclass deviation in its bound grows with the number of negatives, and that the harm is expected once that number is of the order of the number of classes.

![[With k negatives the coefficient of the intraclass deviation grows like k over the number of classes]]

The theorem bounds, with probability at least $1-\delta$, the average supervised loss of the mean classifier of the empirical minimizer $\hat{f}$ of the unsupervised loss by a bound that must hold at every function of the class; the informal statement of the main text says "for all $f$ of the class", which quantifies the comparator on the right-hand side, not the learned representation. It does not say at which $k$ the bound stops being useful, and the source's own report of a threshold is its Figures 2(a) and 2(b), where accuracy stops rising past some number of negatives on two datasets.

- [[chuang2020debiased]] proves the opposite direction for an objective that corrects the sampling: the biased loss is at least the unbiased loss plus a bias term that grows as the ideal loss falls, and the debiased loss has no such term.

![[Sampling bias bounds the unbiased contrastive loss from above]]

![[The debiased contrastive loss bounds the supervised loss of the mean classifier]]

Together these two say that minimizing the loss trained in practice is not minimizing the loss one wants, by a gap that widens as the representation improves — the source's own words, under its Lemma 1 — and the wiki's joining of the two adds that the gap can be removed from the objective at the price of an estimate of the positive distribution. What the source does not say is what that estimate costs when the classes are not uniform, which its own Section 5.5 reports its benchmarks violating; that gap is the wiki's. Nor does it say how the correction interacts with the number of negatives: its bound needs at least the number of classes less one, $K-1$ negatives.

- [[robinson2021contrastive]] proves that the hardness-biased negative distribution converges to the worst case over true negatives as the concentration parameter grows, and measures that a larger concentration parameter does not always help when the correction for false negatives is only approximate.

![[Hard negative sampling converges to the worst case over true negatives]]

![[A larger concentration parameter does not always improve hard negative sampling]]

The first is a limit statement about the population objective and the second an observation on two datasets with one architecture; neither measures the fraction of same-class negatives that survives the correction, which is the quantity the question is about.

- [[yeh2022decoupled]] shows that the batch size enters the InfoNCE gradient through one multiplier per anchor, small when the task is easy and the batch small, and removes it.

![[The decoupled contrastive loss removes the multiplier that couples the positive and the negative terms]]

This is the one of the four in which the batch size acts through the objective rather than through the fraction of same-class negatives, and it says nothing about classes: its negatives are every other view of the batch, whether or not it shares the anchor's class. The source reports that removing the term keeps the objective function invariant to batch-size sensitivity (Section 2); the wiki's reading is that this answers the question by changing the loss rather than by finding its threshold.

## What a solution would have to show

A solution would have to give the batch size, or the number of negatives, at which adding negatives stops helping, as a function of a measurable property of the data. Concretely:

- A statement in the setting of [[With k negatives the coefficient of the intraclass deviation grows like k over the number of classes]]: given a class distribution with an overlap that is not assumed uniform, a bound on the supervised loss of the mean classifier in which the number of negatives and the overlap appear separately, and from which a value of the number of negatives beyond which the bound degrades can be read. The theorem in hand gives the coefficient for any class distribution and the clean form $k$ over the number of classes for uniform classes and a small $k$; what it would have to add is a form of the coefficient that reads the overlap separately from the number of classes, and the point at which the two terms of the bound trade.
- A measurement that could falsify it, which is the wiki's proposal and not any source's: at a fixed number of classes, if the negatives were drawn independently of the anchor's class — an assumption none of the four states for batch negatives — the fraction of same-class negatives in a batch would be a known function of the overlap, so a sweep of the batch size on datasets of known and different overlap should move the turning point in the direction the overlap predicts. No source in hand reports the fraction of same-class negatives it trained on, and none reports a turning point on two datasets with different overlaps.
- What the corrections in hand would have to explain: [[The debiased contrastive loss bounds the supervised loss of the mean classifier]] removes the bias from the objective and [[A larger concentration parameter does not always improve hard negative sampling]] shows the removal is partial in practice; a solution would have to say how large the residual bias is as a function of the overlap and of the quality of the estimate of the positive distribution, and at which batch size that residual overtakes the benefit of the negatives.
- What the results above leave out, as the wiki reads the four: none states the question, none measures the same-class fraction of its own negatives, none varies the overlap between two datasets with the same architecture, and the two empirical findings are on datasets whose class distributions differ in balance as well as in overlap — the wiki's reading of those datasets, which none of the sources compares. [[saunshi2019theoretical]] states the general case of its theorems in its appendix and takes the distribution over the classes of a task to be uniform in its main text; its threshold claim is an experiment, so it is a claim about no case rather than about the general one.

## Approaches tried

- **Remove the false negatives from the objective.** [[chuang2020debiased]] corrects the sampling by subtracting the mean over positive samples from the estimate of the negative expectation and truncating it below, and proves the corrected loss bounds the supervised loss of the mean classifier. It went as far as a bound with no bias term and no threshold: the correction needs the positive distribution, which is approximated by augmentations, and the source's own Section 5.5 reports the class distribution of its benchmarks is not uniform, which its theory assumes.
- **Choose the negatives by hardness.** [[robinson2021contrastive]] reweights the data distribution by an exponential of the similarity to the anchor and conditions on true negatives, and proves the family converges to the worst case over true negatives. It stopped at the limit of the population objective and at an ablation showing that a large concentration parameter hurts when the conditioning is partial; it does not say at which concentration parameter, for a given overlap, the conditioning stops being enough.
- **Change the loss so the batch size stops mattering.** [[yeh2022decoupled]] removes the multiplier that couples the positive and the negative terms of the InfoNCE gradient and reports results competitive without a large batch. It answers a different question — the sensitivity of the gradient to the batch size, not the correctness of its negatives — and its own Section 5 reports the gain over the InfoNCE baseline is smaller at large batch size.
- **Bound what more negatives cost.** [[saunshi2019theoretical]] proves the coefficient of the intraclass deviation grows with the number of negatives and reports that accuracy stops rising past some number of them. It is the closest to the question and stops short of it: the approximation $\beta \approx k/|\mathcal{C}|$ is for uniform classes and a small $k$, the theorem itself holds for any class distribution, the threshold is an experiment on two datasets, and the source's remedy is a different algorithm — blocks of similar points — rather than a bound on the number of negatives.
