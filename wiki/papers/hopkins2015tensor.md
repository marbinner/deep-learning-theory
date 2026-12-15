---
type: paper
title: "Tensor principal component analysis via sum-of-squares proofs"
authors: ["Samuel B. Hopkins", "Jonathan Shi", "David Steurer"]
year: 2015
venue: "Conference on Learning Theory (COLT) 2015"
arxiv: "1507.03269"
doi:
summary: "Sum-of-squares algorithms and lower bounds for the spiked tensor model, including a tensor-unfolding analysis at the conjectured threshold in the asymmetric model and for symmetric noise of order three."
review: draft
---

## What it shows

- **The two noise models** (Problems 1.1 and 1.3). The asymmetric spiked tensor model has an order-$3$ observation with independent standard Gaussian noise entries, and the symmetric model has noise that is the average over all permutations of such a tensor. The source writes the dimension as `n` and the signal-to-noise ratio as `\tau`; its footnote 1 relates this to the normalization of [[montanari2014statistical]] by $\beta \approx \tau/\sqrt d$.
- **Degree-four sum-of-squares algorithms and lower bounds** (Theorems 1.4 and 1.5). For order $3$, a polynomial-time semidefinite algorithm recovers the planted vector once $\tau$ exceeds $d^{3/4}(\log d)^{1/4}/\varepsilon$ under both noise models, while the degree-four relaxation cannot certify below $O(d^{3/4}/\log(d)^{1/4})$. For every odd order $k$, Theorems 1.8 and 7.1 give recovery once $\tau$ exceeds $d^{k/4}(\log d)^{1/4}/\varepsilon$ in the asymmetric model; Remark 1.9 says the corresponding statements hold in the symmetric model except the running-time claim, which is conjectured.
- **Tensor unfolding in the asymmetric model** (Theorems 5.8 and 7.2). For order $3$, Algorithm 5.7 takes the leading singular vector of the squarest unfolding and recovers the planted vector once $\tau \ge d^{3/4}/\varepsilon$. For every odd order $k$, Theorem 7.2 proves recovery at $\tau \gtrsim d^{k/4}/\varepsilon$ by a tensor-unfolding algorithm. This attains the signal-to-noise ratio conjectured by [[montanari2014statistical]] in the asymmetric model; the exact threshold for every unfolding in that model is proved by [[benarous2021long]].
- **Tensor unfolding in the symmetric model of order three** (Section 5.5, Algorithm 5.14, and Theorem 5.17). For symmetric Gaussian noise of order $3$, the paper rotates the coordinates, partitions them randomly into three parts, takes the leading singular vectors of three centered restricted unfolding Gram matrices, and outputs their rotated-back sum. Once $\tau \ge d^{3/4}/\varepsilon$ and $\varepsilon \ge \log d/\sqrt d$, this recovers the planted vector with inner product at least $1-O(\varepsilon)$ with high probability in almost linear time. The paper says the algorithm is "not precisely identical" to the unfolding algorithm of [[montanari2014statistical]] but is "based on tensor unfolding with only superficial modifications".

## Limits

- The symmetric-noise result of Theorem 5.17 is only for order $3$, and for a randomized block modification of tensor unfolding rather than the single squarest unfolding of [[Tensor unfolding]]. The higher-order Theorem 7.2 is stated for independent, asymmetric noise; Section 7 says the symmetric higher-order case is conjectured, and the conclusion lists removing the rotations and block decomposition for symmetric noise as an open problem. The introduction's Theorem 1.10 says the odd-order algorithm continues to hold for symmetric noise, but no proof for symmetric orders above three is given, and Section 7 states the asymmetric version as what is proved.
- The paper proves recovery above the threshold, not failure below it. Its lower bound is for the degree-four sum-of-squares relaxation, not for tensor unfolding.
- The paper uses `\succsim` (defined as `\Omega`) in its own asymptotic notation in Section 7; this note writes the thresholds in the wiki's notation. The source writes the dimension `n` and the signal-to-noise ratio `\tau`; this note translates them to $d$ and to $\beta$ or $\tau$ as declared below.

> [!notation]
> - $\tau$ — the signal-to-noise ratio in the source's normalization, in which the noise entries have unit variance; the source writes the dimension `n`.
> - $\beta$ — the signal-to-noise ratio of the [[Spiked tensor model]], related to the source's $\tau$ by a constant multiple of $\sqrt d$.
> - $\varepsilon$ — a positive accuracy parameter.
