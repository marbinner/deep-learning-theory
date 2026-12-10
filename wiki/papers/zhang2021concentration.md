---
type: paper
title: "Concentration Inequalities for Statistical Inference"
authors: [Huiming Zhang, Song Xi Chen]
year: 2021
venue: "Communications in Mathematical Research 37(1), 1-85"
arxiv: "2011.02258"
doi: 10.4208/cmr.2020-0041
summary: A review of concentration inequalities for statistical inference, from the distribution-free bounds to sub-Gaussian, sub-exponential, sub-Gamma and sub-Weibull tails, with applications to high-dimensional statistics.
review: draft
---

## What it shows

- Collects the tail bounds for a sum or a function of independent random variables: first the distribution-free ones (Markov, Chebyshev, Chernoff, Hoeffding, McDiarmid, Azuma-Hoeffding, Section 2), then the four classes of distributional assumptions, namely sub-Gaussian (Section 3), sub-exponential (Section 4), sub-Gamma with Bernstein's inequality (Section 5), and sub-Weibull (Section 6).
- Gives the constants explicitly, both for the classical statements and for sharper variants from the authors, as the abstract and the introduction say.
- Applies the bounds to empirical processes and to high-dimensional statistics, including linear and Poisson regression with a diverging number of covariates and the concentration of random matrices (Sections 7 and 8), as the abstract and the introduction outline.

## Limits

- It is a review, not a textbook: the lemmas and corollaries are existing results and are usually stated without proof, as the introduction says, and the proofs it gives are for a few fundamental inequalities and for the authors' sharper constants.
- The distribution-dependent statements are tail bounds under the exponential moment conditions it names, but Section 2 is distribution-free: Markov's inequality (Lemma 2.1) needs only a non-decreasing positive function of the variable, and Hoeffding's and McDiarmid's bounds need boundedness or bounded differences, not a moment condition. The constants of the sharper variants are specific to its derivations.
