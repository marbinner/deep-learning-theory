---
type: paper
title: "Exponential Savings in Agnostic Active Learning through Abstention"
authors: [Nikita Puchkin, Nikita Zhivotovskiy]
year: 2022
venue: "IEEE Transactions on Information Theory, 68(7), 4651-4665; this wiki quotes the arXiv preprint (arXiv:2102.00451)"
arxiv: "2102.00451"
doi: "10.1109/TIT.2022.3156592"
summary: Exponential label savings in pool-based active classification with a reject option at a small price, and a necessary and sufficient condition for exponential savings in the standard agnostic setup under Massart's noise.
review: draft
---

## What it shows

- Recalls the lower bounds of Kääriäinen (2006) that frame the paper: under arbitrary noise, active learning cannot bypass the agnostic passive bound of order the inverse squared error, $\Omega(1/\varepsilon^2)$ (Kääriäinen's observation 1, discussed in Example 1.1); under misspecification with deterministic labels, no improvement is possible even without noise, and for a class with infinite diameter Kääriäinen's Theorem 3 gives the bound $\Omega\!\left(\frac{R(f^{\star})^{2}}{\varepsilon^{2}}\log\frac{1}{\delta}\right)$ (quoted around Theorem 4.1); and under bounded (Massart) noise with the Bayes optimal rule in the class, the savings are essentially the realizable ones.
- Theorem 3.1: when the learner may output a classifier with a reject option and is measured in Chow's risk, in which abstaining costs a fixed price a little below the loss of a random guess, there is an active learning algorithm that for any distribution and any class of finite VC dimension requests a number of labels bounded by the VC dimension times the disagreement coefficient at the target error, up to logarithmic factors and the price, and reaches excess Chow's risk at most the target error with high probability; with a bounded disagreement coefficient the bound is logarithmic squared in the inverse error (Example 1.3), and the algorithm abstains rarely under bounded noise (Proposition 3.6).
- Theorem 4.1: under Massart's noise condition with a known positive margin, a standard active learner reaches the excess risk of the best classifier in the class with a number of labels bounded in terms of the VC dimension, the disagreement coefficient and the diameter of the class, without assuming the Bayes optimal rule is in the class; combined with the lower bounds of Kääriäinen (2006) and Hanneke and Yang (2015) this characterises exponential savings for all distributions satisfying Massart's condition: possible if and only if both the star number and the diameter of the class are finite (Theorem 1.4).
- The abstention result is robust to model misspecification: it avoids both known reasons for the inverse-squared-error lower bound, arbitrary noise and misspecification.

## Limits

The savings under abstention are measured in Chow's risk, where abstaining has a fixed price; the standard two-valued setup keeps the inverse-squared-error lower bounds unless Massart's noise condition holds with a positive margin, and even then the characterisation needs both the star number and the diameter of the class finite, which the paper notes is unlikely to hold simultaneously for any non-trivial class of interest. The minimax statements are distribution-free over the marginal of the unlabeled data; distribution-dependent bounds replace the star number by the disagreement coefficient. The algorithm of Theorem 4.1 is improper, and whether improper learning is necessary there is left open (Remark 4.3).
> [!notation]
> - $\varepsilon$ — the target excess risk.
> - $\delta$ — the confidence parameter: the guarantee holds with probability at least $1-\delta$.
