---
type: paper
title: "The Quasi-Polynomial Low-Degree Conjecture is False"
authors: [Rares-Darius Buhai, Jun-Ting Hsieh, Aayush Jain, Pravesh K. Kothari]
year: 2025
venue: "arXiv preprint"
arxiv: "2505.17360"
summary: "Refutes the quasi-polynomial-time form of Hopkins's low-degree conjecture with a Reed–Solomon list-decoding counterexample, and gives a non-product null whose top eigenvalue beats high-degree polynomials."
review: draft
---

## What it shows

The paper tests the low-degree conjecture of Hopkins, in the form of its Conjecture 1.2: for a uniform product null on $\{0,1\}^{\binom{M}{J}}$ and an $S_M$-invariant planted distribution, bounded degree-$D$ advantage should rule out any test in time $M^{D/\mathrm{polylog}(M)}$ that distinguishes the resampled planted distribution from the null with probability $1-o(1)$. The source writes the number of coordinates as `n` and the tensor order as `k`, and the two distributions as `P_n` and `Q_n`; this note writes $M$, $J$, $\mu$ and $\nu$.

- For every fixed $J\ge 2$ and small $\varepsilon>0$, there is an $S_M$-symmetric distribution $\mu$ over symmetric $J$-tensors with degree-$M^{1-6\varepsilon}$ advantage exactly zero, and a distinguisher for the resampled planted distribution from the uniform null running in time $M^{O(\log^{1/(J-1)}M)}$ that succeeds with probability $1-\exp(-M^{1-O(\varepsilon)})$ (Theorem 2.1). For $J=2$ this is quasi-polynomial time, and the conjecture is false as stated (Theorem 1.3); whether the distinguisher can be brought to polynomial time is left open (Section 1.2). The construction is a permutation-resilient, efficiently list-decodable code built from Reed–Solomon codes in their list-decoding regime (Observation 1.5 and Section 2).
- In the rectangular setting, where the symmetry is relaxed to independent permutations of the modes, the construction gives a polynomial-time distinguisher for $3$-tensors in $\{0,1\}^{\sqrt{\log M}\times\sqrt{\log M}\times M}$ with an $(S_{\sqrt{\log M}}\times S_{\sqrt{\log M}}\times S_{M})$-symmetric planted distribution and zero advantage through degree $M^{1-6\varepsilon}$ (Theorem 2.4, Remarks 2.3), which refutes the heuristic that polylogarithmic-degree indistinguishability rules out polynomial-time noise-tolerant distinguishing; this example is not an instance of Conjecture 1.2, since it is not $S_M$-symmetric.
- The Boolean counterexample extends to the Gaussian null with the Ornstein–Uhlenbeck noise operator, by taking entry-wise signs and applying Sheppard's lemma (Remark 2.2).
- A second, non-product example: there are rotation-invariant distributions $\mu$ and $\nu$ over symmetric real matrices whose degree-$M^{1/3}$ advantage up to polylogarithmic factors is at most inverse-polylogarithmic, while the test for a positive eigenvalue distinguishes the planted distribution mixed with a null sample from the null in polynomial time (Theorem 3.1, Theorem 1.6 informal). Here $\nu$ is not a product distribution, so the conjecture as stated is not refuted by this example, but it goes against the conventional wisdom that spectral methods are captured by low-degree polynomials.

> [!notation]
> - $M$ — the number of coordinates of the observation; the source writes it `n`.
> - $J$ — the order of the tensor; the source writes it `k`, which this wiki reserves for a count.
> - $D$ — the degree of the polynomial used to measure the advantage.
> - $\mu$ — the planted distribution of the conjecture; the source writes it `P_n`.
> - $\nu$ — the null distribution of the conjecture; the source writes it `Q_n`.
> - $\varepsilon$ — the resampling rate of the noise applied to the planted distribution.


## Limits

- The Boolean counterexample satisfies every condition of the conjecture, but its distinguisher runs in quasi-polynomial time $M^{O(\log^{1/(J-1)}M)}$, not polynomial time, for the square symmetric setting; the paper asks whether the running time can be brought to polynomial and notes that the rectangular version already achieves it (Section 1.2).
- A concurrent work shows the conjecture is true for $J=1$, so together the two results resolve the Boolean alphabet case at all degrees (Section 1.1 of this paper, citing the concurrent work).
- The eigenvalue example has a non-product null, which the conjecture's assumptions exclude.
