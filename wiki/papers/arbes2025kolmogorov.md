---
type: paper
title: "The Kolmogorov N-width for linear transport: exact representation and the influence of the data"
authors: [Florian Arbes, Constantin Greif, Karsten Urban]
year: 2025
venue: "Advances in Computational Mathematics 51, article 13"
arxiv: "2305.00066"
doi: "10.1007/s10444-025-10224-0"
summary: "Computes exactly how well linear spaces of a given dimension approximate all translates of a periodic function: the squared mean error is the sum of the squared Fourier coefficients that the space leaves out."
review: draft
---

## What it shows

A profile that moves at constant speed keeps its shape. All its positions together form a set of functions, and the paper asks how well a linear space of few dimensions approximates all of them. The error is the distance in the mean square over the unit interval. It is taken either on average over the shifts or for the worst shift. The dimension of the space is written $k$ here and `N` in the paper.

The profile $g$ is a real function with period two that is square integrable. The set consists of its translates by every shift between zero and one, each looked at on the unit interval. The exact results need a symmetry: after a shift by one, $g$ returns either to itself or to its negative. The paper calls this half-wave symmetric. A function with period one is the first case.

- **Mean error (Lemma 3.2 with Lemmas 4.3 and 4.5).** The best space of dimension $k$ is spanned by sines and cosines, and the squared error is what is left of the Fourier coefficients:

$$\bar\delta_k^2=\sum_{j>k}\gamma_j.$$

The numbers $\gamma_1\ge\gamma_2\ge\dots$ are the halves of the squared Fourier coefficients of $g$ in falling order. Each frequency other than zero counts twice, once for the sine and once for the cosine. If $g$ has period one, they are the squared absolute values of its usual Fourier coefficients on one period (Remark 2.8).

- **Largest error (Theorem 4.7).** If $g$ also has the mean zero and $k$ is even, the same space is best for the worst shift, and $\delta_k=\bar\delta_k$. The reason is that the projection of a translate onto a pair of a sine and a cosine has the same norm for every shift.
- **A jump (Example 4.9).** For the function that is $-1$ on one half of the period and $1$ on the other, the values are $\gamma_{2j-1}=\gamma_{2j}=4/(\pi^2(2j-1)^2)$. So the widths fall like $k^{-1/2}$.
- **Smooth profiles (Section 5.1).** If $g$ has $q$ derivatives in the mean square, where $q$ may be any positive number, the widths fall at least like $k^{-q}$. For functions with period one and odd $k$, Theorem 5.3 gives the exact largest width over all functions of a given size in this sense.
- **Without the symmetry (Proposition 4.10).** For a general $g$ of period two there is only an upper bound, with twice the sum of the values left out.

> [!notation]
> - $g$ — the profile: a real function on the line with period two.
> - $\bar\delta_k$ — the mean square width: the root of the average, over the shifts, of the squared distance of a translate from a linear space of dimension $k$, for the best such space.
> - $\delta_k$ — the Kolmogorov width: the same with the largest distance over the shifts in place of the average.
> - $\gamma_j$ — half of the squared absolute value of a Fourier coefficient of $g$, sorted so that they fall. The coefficients belong to the orthonormal functions $\exp(\mathrm{i}\pi z\nu)/\sqrt2$ on an interval of length two, for all integers $\nu$.
> - $z$ — a point of the line.
> - $\nu$ — an integer, the frequency.
> - $q$ — the number of derivatives.

## Limits

- For odd $k$ the paper proves the formula only for the mean error. It suggests that the largest error does not improve from $k-1$ to $k$, and says that this is not proved (Remark 4.8).
- The shifts are uniform and cover one interval of length one. That is a full period if $g$ has period one, and half a period in the other case. A shorter range of shifts is not covered.
- The formula is for a scalar function of one variable that moves without changing its shape. It says nothing about solutions that change shape, or about functions with values in a space of many dimensions.
- The paper says itself that it is well known that spaces of eigenfunctions are best for the mean error (after Lemma 3.2).
- Nothing in the paper is about neural networks or training.

Read for this note: the third arXiv version, of November 2024, Sections 2 to 4 and Section 5.1. The numerical part was not read, and the published paper was not compared.
