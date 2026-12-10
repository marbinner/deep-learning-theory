---
type: paper
title: "Gradient Descent Can Take Exponential Time to Escape Saddle Points"
authors: [Simon S. Du, Chi Jin, Jason D. Lee, Michael I. Jordan, Barnabás Póczos, Aarti Singh]
year: 2017
arxiv: "1705.10412"
venue: "Advances in Neural Information Processing Systems 30 (NIPS 2017)"
summary: Constructs a smooth function with a chain of strict saddles for which randomly initialized gradient descent needs exponentially many steps to reach a local minimum, while perturbed gradient descent needs polynomially many.
review: draft
---

## What it shows

- Collects the smoothness definitions the paper works with, a bounded function, a Lipschitz gradient and a Lipschitz Hessian, and defines the [[Strict saddle|strict saddle]] and the second-order stationary point (Section 2, Definitions 2.1 to 2.5).
- Quotes Theorem 2.6 of [[lee2016gradient]]: with a Lipschitz gradient, a step size below one over its constant, convergent iterates and an initialization with a density, gradient descent converges almost surely to a second-order stationary point, with no rate.
- Quotes Theorem 2.7 of the paper the perturbed gradient descent of its Algorithm 1 comes from, Jin, Ge, Netrapalli, Kakade and Jordan, *How to escape saddle points efficiently*, ICML 2017: perturbed gradient descent reaches an approximate second-order stationary point with probability one minus a small failure probability, in a number of iterations that grows polynomially in the dimension when the smoothness constants of the objective do not, and polylogarithmically in the accuracy and in the reciprocal of the failure probability. That paper is not opened and has no note of its own yet, so the theorem is quoted here as [[du2017gradient]] states it.
- Theorem 4.1: there is a function with the three smoothness constants at most polynomial in $d$ for which gradient descent with a uniform initialization in $[-1,1]^d$ stays $\Omega(1)$ away from any local minimum for any number of steps up to $\mathrm{e}^{\Omega(d)}$, with probability one, while perturbed gradient descent reaches a local minimum in a number of iterations polynomial in $d$ and in the reciprocal of the accuracy sought, with probability one minus an exponentially small term; Corollaries 4.2 and 4.3 extend it to approximate second-order stationary points and to every initialization whose mass lies in an $\ell_\infty$ ball, the Gaussian initialization included.
- Reports simulations of the construction at five and at ten parameters, where the number of steps gradient descent needs to leave a saddle grows by a fixed factor at each saddle and the number that perturbed gradient descent needs stays about the same (Section 5, Figures 3 and 4).

## Limits

The exponential lower bound is for one constructed function, not for a network's loss; the construction places the local minima outside the initialization region, and the paper states that whether gradient descent is slow when a local optimum lies inside it is open (Section 6). The perturbed-gradient guarantee is a quotation of another paper's theorem and is not stated as its own result here.

## What this note holds

The text is arXiv's rendering of 1705.10412, the preprint of this paper, "Accepted by NIPS 2017" per its own comment; the venue and the volume come from the proceedings page `https://papers.nips.cc/paper_files/paper/2017/hash/f79921bbae40a577928b76d2fc3edc2a-Abstract.html`, volume 30, Advances in Neural Information Processing Systems 30.

The two author orders disagree and the note follows the paper. The arXiv text of 1705.10412 and the title page of the published PDF at `https://proceedings.neurips.cc/paper_files/paper/2017/file/f79921bbae40a577928b76d2fc3edc2a-Paper.pdf` both list Barnabás Póczos fifth and Aarti Singh sixth, and that is the order on the note. The `citation_author` metadata of the proceedings page above lists Aarti Singh fifth and Barnabas Poczos sixth, the other way round; a reader of the PDF sees the order the note carries.