---
type: paper
title: "Minimax Analysis of Active Learning"
authors: [Steve Hanneke, Liu Yang]
year: 2015
venue: "Journal of Machine Learning Research, 16(109):3487-3602, 2015; this wiki quotes the arXiv preprint (arXiv:1410.0996, 2014), which is the version the quotes are copied from"
arxiv: "1410.0996"
doi:
summary: Distribution-free upper and lower bounds on the minimax label complexity of pool-based active learning under several noise models, characterised by the star number and compared with passive sample complexities.
review: draft
---

## What it shows

- Defines the minimax label complexity of pool-based active learning for a hypothesis class of given VC dimension and star number, over the sets of distributions that satisfy each noise model, and gives upper and lower bounds on it, matching up to logarithmic factors (Theorems 3 to 8).
- Realizable case (Theorem 3): the minimax label complexity is logarithmic in the passive sample complexity when the star number is finite, a nearly-exponential improvement over the inverse-error dependence of passive learning, and of the same order as the passive sample complexity when the star number is infinite (Section 6).
- Tsybakov noise (Theorem 5): in the high-noise regime the label complexity no longer depends on the star number beyond logarithmic factors, and for every exponent in the noise condition the active minimax label complexity is asymptotically smaller than the passive minimax sample complexity; the paper calls this its primary contribution.
- Benign noise (Theorem 7) and Tsybakov noise (Theorem 5): in the high-noise regime — for Tsybakov noise when the exponent is at most $1/2$, for benign noise when $\nu\geq\sqrt{\varepsilon}$ — the distinctions between classes of a given VC dimension essentially vanish; bounded noise (Theorem 4) keeps the class's star number in its bound.
- Section 6 compares each active bound with the known passive minimax sample complexity: the source proves that in the realizable case a finite star number is necessary and sufficient for the active complexity to be asymptotically smaller than the passive one, and states "similar asymptotic behavior" for bounded noise — polylogarithmic improvement when the star number is finite, and of the same order as passive learning when it is infinite.
- Section 7.1 relates the complexity measures of the prior literature (the disagreement coefficient, the splitting index, the version space compression set size) to the star number in the worst case over distributions.

## Limits

All results are distribution-free: the bounds hold uniformly over the distributions in the noise model, and the paper notes that distribution-dependent bounds in terms of the disagreement coefficient can be strictly better. Several bounds have gaps between the upper and lower bounds (Theorems 6 and 8 leave open whether the stronger improvements known for benign noise hold under the Bernstein class condition and agnostic noise), and the authors conjecture refinements. The results are worst-case over distributions and hypothesis classes and say nothing about the labels a particular learner requests on a particular dataset.
> [!notation]
> - $\varepsilon$ — the target excess risk.
> - $\nu$ — the noise level of the benign noise condition, as in [[Randomized label flipping]].
