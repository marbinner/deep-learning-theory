---
type: paper
title: "Estimating the probability that a given vector is in the convex hull of a random sample"
authors: [Satoshi Hayakawa, Terry Lyons, Harald Oberhauser]
year: 2023
venue: "Probability Theory and Related Fields 185, 705–746"
arxiv: "2101.04250"
doi: "10.1007/s00440-022-01186-1"
summary: "Bounds how many draws of a random vector are needed before a given point is a weighted average of them with probability one half, for any distribution, by the smallest probability of a half-space that has the point on its boundary."
review: draft
---

## What it shows

Draw a random vector in $q$ dimensions $k$ times, independently. When is a given point in the convex hull of the draws, that is, a weighted average of them with weights that are not negative and add up to one? Let $P_k$ be the probability of this event, and $N$ the smallest $k$ with $P_k\ge\frac12$. The answer depends on the Tukey depth $\alpha$ of the point: the smallest probability of a closed half-space that has the point on its boundary. Below, the point is the origin, which is no restriction, since the distribution can be shifted.

- **A formula for symmetric distributions, quoted from Wendel (1963) (Eq. 1).** Let the vector and its negative have the same distribution, and let the first $q$ draws be linearly independent with probability one. Then

$$P_k=1-\frac1{2^{k-1}}\sum_{j=0}^{q-1}\binom{k-1}{j},$$

and so $N=2q$. The paper quotes from Wagner and Welzl (2001) that the right side is an upper bound on $P_k$ for every distribution with a density (Theorem 6). It extends the bound to every distribution for which $q$ draws have the origin in their hull with probability zero (Theorem 8).

- **Any distribution (Theorem 14).** If $\alpha>0$ and $k\ge3q/\alpha$, then

$$P_k>1-2^{-q}.$$

The theorem also has a version with a tolerance $\varepsilon\ge0$. There the event is that the origin is at distance at most $\varepsilon$ from the hull. The half-spaces in the definition of the depth are moved by $\varepsilon$ so that they contain the origin in their interior.

- **Both sides (Theorem 16).** For any distribution,

$$\frac1{2\alpha}\le N\le\Bigl\lceil\frac{3q}\alpha\Bigr\rceil .$$

- **Bounded vectors (Proposition 17).** Let the vector $v$ have mean zero and an invertible covariance matrix $V$, and let $\lVert V^{-1/2}v\rVert\le\beta$ with probability one. Then

$$\alpha\ge\frac1{2\beta^2},\qquad N\le\lceil6q\beta^2\rceil .$$

- **Unbounded vectors (Theorem 19).** With mean zero and an invertible covariance matrix, $N$ is also bounded by $q$ times a constant that depends on the third absolute moments of the vector after whitening.

> [!notation]
> - $v$ — the random vector, `X` in the paper.
> - $q$ — its dimension, `d` in the paper.
> - $P_k$ — the probability that the origin is in the convex hull of $k$ independent draws of $v$.
> - $N$ — the smallest number of draws for which this probability is at least one half.
> - $\alpha$ — the Tukey depth of the origin: the smallest probability of a closed half-space that has the origin on its boundary.
> - $\varepsilon$ — the tolerance in the distance from the hull.
> - $V$ — the covariance matrix of $v$. $V^{-1/2}v$ is the vector after whitening.
> - $\beta$ — a bound on the length of the whitened vector, `B` in the paper.

## Limits

- $N$ belongs to the probability one half. For a probability near one, use Theorem 14 or the sharper bound of Proposition 13.
- The event is that the origin is in the closed hull. The paper does not say how large the weights are, or how far the origin is from the boundary of the hull.
- The draws are independent and have the same distribution. A fixed data set, or draws that depend on each other, are not covered.
- The gap between the two sides of Theorem 16 is a factor of the order $q$. The upper side is sharp up to a constant for the normal distribution, and the paper has examples near the lower side (Remark 4).
- If the depth is zero, the origin is with probability one not in the hull of finitely many draws, and the bounds are empty (Proposition 11).
- Eq. (1) and the theorem of Wagner and Welzl are quoted. J. G. Wendel, "A problem in geometric probability", Mathematica Scandinavica 11 (1963), 109–111, was not read for this note.
- Nothing in the paper is about neural networks or training.

Read for this note: the second arXiv version, of March 2021, Sections 1 to 4 up to Theorem 19, with the proofs of Theorems 14 and 16 and Proposition 17. The published paper was not compared.
