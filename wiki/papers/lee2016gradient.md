---
type: paper
title: "Gradient Descent Only Converges to Minimizers"
authors: [Jason D. Lee, Max Simchowitz, Michael I. Jordan, Benjamin Recht]
year: 2016
arxiv: "1602.04915"
venue: "29th Annual Conference on Learning Theory, PMLR volume 49, pages 1246 to 1257"
url: "https://proceedings.mlr.press/v49/lee16.html"
summary: Shows that the set of initializations from which gradient descent converges to a strict saddle has probability zero, and that with a countable saddle set and convergent iterates the limit is a local minimizer almost surely.
review: draft
---

## What it shows

- Defines the [[Critical point|critical point]], the isolated one, the local minimum, the local maximum and the [[Strict saddle|strict saddle]] as the fixed points of the map of one step of gradient descent, and the global stable set of a critical point as the initializations that converge to it (Section 2, Definitions 2.1 to 2.3).
- Explains the picture on a non-convex quadratic and on the function $\tfrac12 x^2 + \tfrac14 y^4 - \tfrac12 y^2$ of its Section 3: the stable set of the saddle is the span of the eigenvectors of the positive eigenvalues, a set of measure zero, so a random initialization misses it with probability one. The same function is the second worked example of the article on this subject, which [[panageas2016gradient]] takes from this paper as its reference [12].
- Theorem 4.1: for a twice continuously differentiable function and a strict saddle, gradient descent with a constant step size below $1/L$, $L$ the constant of the Lipschitz gradient, converges to the saddle with probability zero. This is the result the paper is known for, and [[du2017gradient]] states it as its own Theorem 2.6.
- The proof in Section 4: Proposition 4.5 says the map of one step is a diffeomorphism below $1/L$, its inverse being given by the proximal point algorithm, so the Stable Center Manifold theorem gives the strict saddle a local stable set of dimension equal to the number of non-negative eigenvalues of the Hessian and hence of measure zero; the global stable set is the countable union of its preimages under the map, so it too has measure zero.
- Corollary 4.6, Remark 4.7 and Theorem 4.8: if the saddle points are all strict and at most countably many, the iterates converge to a saddle with probability zero, isolated saddles give at most countably many, and with the iterates converging at all they converge to a local minimizer with probability one. Two sufficient conditions for the iterates to converge follow: compact sublevel sets (Proposition 4.9) and the Łojasiewicz gradient inequality (Definition 4.10 and Proposition 4.11), which every analytic function satisfies and which gives a linear rate at a minimizer.

## Limits

The theorem is a statement about the probability of an event and not about a rate: it says the initializations that converge to a strict saddle form a set of measure zero and says nothing about how long the escape takes, which is what [[Gradient descent takes exponential time to escape a chain of strict saddles]] shows can be exponential. The strictness of the saddle is assumed, and the paper says the case of degenerate critical points, those with zero eigenvalues, is more delicate; the countability of the saddle set is what Corollary 4.6 needs to reach a local minimizer, and it is the assumption of isolated critical points that [[Gradient descent from almost every initialization avoids strict saddles without assuming isolated critical points]] removes.

## What this note holds

The text is arXiv's rendering of 1602.04915, the preprint of this paper, submitted to COLT 2016; the title, the venue and the pages on the note are the published version's, the page of the proceedings of the 29th Annual Conference on Learning Theory, which gives the same four authors in this order, the volume 49 of the Proceedings of Machine Learning Research, the pages 1246 to 1257 and the abstract quoted below:

> We show that gradient descent converges to a local minimizer, almost surely with random initial-ization. This is proved by applying the Stable Manifold Theorem from dynamical systems theory.

The two versions differ in their title and in their numbering. The preprint is titled "Gradient Descent Converges to Minimizers", without the "Only" the published version and the bibliography of [[du2017gradient]] carry, and it numbers its theorems 4.1, 4.6 and 4.8 where the published version numbers them 4, 9 and 11; the statements are the same, and the text opened for this note is the preprint's, so its own numbering is what the bullets above use. Nothing on this wiki quotes the published version's own numbering: [[du2017gradient]], which quotes this theorem, states it as its Theorem 2.6, and that is the quote the pages on this subject carry.
