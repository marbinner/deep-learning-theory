---
type: paper
title: "Long Random Matrices and Tensor Unfolding"
authors: ["Gérard Ben Arous", "Daniel Zhengyu Huang", "Jiaoyang Huang"]
year: 2021
venue:
arxiv: "2110.10210"
doi:
summary: "A phase transition for rank-one perturbations of very rectangular random matrices, applied to tensor unfolding: in the asymmetric spiked tensor model every unfolding has the exact threshold d^((k-2)/4)."
review: draft
---

## What it shows

- **Long random matrices** (Theorems 2.3 and 2.4). Take a rectangular matrix with independent entries of mean zero, variance one over the number of rows, and bounded moments, whose number of columns may grow as any power of its number of rows. Add a rank-one signal of strength $\beta$. The largest singular value separates from the bulk, and its singular vectors correlate with the signal, exactly when $\beta$ exceeds the fourth root of the ratio of columns to rows. The theorems give the location of the outlier and the overlaps of the singular vectors, also near the threshold.
- **Tensor unfolding** (Theorem 3.2). Take the asymmetric rank-one spiked tensor model of order $k$ in dimension $d$, where the noise entries are independent with variance $1/d$, and unfold the tensor along any $q \leq k/2$ of its axes. If the signal-to-noise ratio is $\beta = \varrho\, d^{(k-2)/4}$, the top left singular vector of the unfolding correlates with the vectorized signal when $\varrho > 1$, with the overlap given explicitly. When $\varrho < 1$ its overlap tends to zero. The threshold is the same for every choice of the axes. This is the threshold that Montanari and Richard (2014) conjectured.
- A simple algorithm (Algorithm 1) unfolds along each single axis in turn and estimates each signal vector and the signal-to-noise ratio. Above the same threshold, each estimated vector has an overlap with its signal vector that tends to $\sqrt{1 - \varrho^{-4}}$ (Theorem 3.3).

## Limits

- The tensor results are for the asymmetric model, in which all entries of the noise tensor are independent and the signal vectors may differ. The symmetric spiked tensor model of Montanari and Richard, with symmetrized noise, is not treated.
- The results are asymptotic in the dimension at a fixed order $k$, with high probability. Below the threshold, the theorem shows only that the unfolding fails; it says nothing of other algorithms.
- The source writes the dimension `n`; this note writes $d$.

> [!notation]
> - $\beta$ — the signal-to-noise ratio of the spiked tensor or of the rank-one signal.
> - $\varrho$ — the signal-to-noise ratio divided by $d^{(k-2)/4}$; the source writes it `\lambda`.
> - $q$ — the number of axes of the tensor that become the rows of the unfolding.
