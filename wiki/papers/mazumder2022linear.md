---
type: paper
title: "Linear regression with partially mismatched data: local search with theoretical guarantees"
authors: ["Rahul Mazumder", "Haoyue Wang"]
year: 2022
venue: Mathematical Programming 197(2), 1265–1303
arxiv: "2106.02175"
doi: 10.1007/s10107-022-01863-y
summary: A greedy local search over permutations recovers a linear regression whose response order is shuffled by a bounded number of mismatches, with linear convergence to the noise level and an estimation-error bound.
review: draft
---

## What it shows

- A greedy local-search algorithm over permutations that, under Assumptions 3.1 and 3.4, converges linearly in the objective to at most 36 times the squared noise pushed through the centered design, and exactly to the optimum in the noiseless case (Theorem 3.5).
- Support detection: after at most $\rho/2$ iterations the support of the true permutation is contained in the support of the current iterate (Proposition 3.3).
- An estimation-error bound for the regression coefficients of order $(r+d)$ times the squared noise level over the sample size, under Assumptions 3.1, 3.4 and 3.7 (Theorem 3.8), with an iteration complexity of $O(n)$ steps to reach a one-step objective decrease of the noise scale (Theorem 3.9).
- An approximate local-search step that scales to larger instances (Section 4).

> [!notation]
> - $r$ — the number of mismatched pairs: the count of records whose response is moved by the unknown permutation $P^\star$.
> - $\rho$ — the search width of the local search: the bound $10C_1 r U^2/\delta^2 + 4$ that the paper assumes on the number of mismatches, with $C_1 > 1$ a constant, $U$ a bound on the spread of the responses and $\delta$ the separation gap of Assumption 3.1(1). The source writes it `R`.
> - $P^\star$ — the unknown permutation matrix that maps the true responses to the observed order.
> - $\delta$ — the separation gap of Assumption 3.1(1): the response of a mismatched record differs from its original response by at least $\delta$. The source writes it `L`.
> - $U$ — a bound on the spread of the responses: $\max_{i,j} |y_i - y_j| \leq U$.
> - $C_1$ — the constant of the search width $\rho$, taken greater than 1.

## Limits

- The guarantees need Assumption 3.1(1): the response of a mismatched record differs from its original response by at least a gap $\delta$; the source does not consider mismatches whose responses are close, for example mismatches that share a coarse category with the matched pair.
- The sample-size requirement $n/\log(n) = \Omega(dr^2)$ (Assumption 3.4(1)) is more stringent than the identifiability threshold $n \geq 2d$; when the sample size is near the threshold, the number of mismatched pairs $r$ must be bounded by a constant (Section 3.1).
- The constant $\rho = 10C_1 r U^2/\delta^2 + 4$ in Assumption 3.1(2) is an artifact of the proof technique; the source says numerical experience suggests it can be much smaller (Section 3.1).
- The theory sets the search width from the unknown mismatch count, $\rho = 10C_1 r U^2/\delta^2 + 4$ (Assumption 3.1(2)), and the source says the constant is an artifact of the proof technique (Section 3.1).