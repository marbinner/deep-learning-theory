---
type: open-problem
summary: "For which matrix sensing operators can two initializations of the same norm lead gradient flow to interpolants of different ranks?"
home: "[[Open problems]]"
prerequisites: ["[[Matrix sensing (definition)]]", "[[Gradient flow (definition)]]"]
status: open
review: draft
---

> [!open]
> For which matrix sensing operators can two initializations of the same norm lead gradient flow to interpolants of different ranks?

> [!notation]
> - $D$ — the side length of the matrix being recovered.
> - $r$ — the factorization dimension, the number of columns of the factor $U$.
> - $Z$ — the fitted positive semidefinite matrix $Z = UU^\top$; $Z^\star$ is the planted target.
> - $\mathcal{A}$ — the measurement operator, with $\mathcal{A}(Z)_i = \langle A_i, Z \rangle$.
> - $A_i$ — the $i$-th measurement matrix.
> - $v$ — the vector of measurements $v = \mathcal{A}(Z^\star)$.
> - $U$ — the factor matrix, in $\mathbb{R}^{D \times r}$; $U_0$ and $U_0'$ are two initial factors and $U(t)$ is the factor at time $t$.
> - $G(U)$ — the factorized objective $G(U) = \frac{1}{8}\lVert \mathcal{A}(UU^\top) - v \rVert^2$.
> - $r_\star$ — the rank of the target $Z^\star$.
> - $\hat r$ — the number of columns of the factor in the incremental-learning theorem.
> - $\mathrm{F}$ — the label of the Frobenius norm.

## The question

No paper states this question as a single conjecture, so the page states no conjecture of its own. What is missing for a precise statement is a class of operators over which the answer is to be given, a fixed notion of the norm on initializations, and a qualification of what counts as an interpolant and as a limit.

The question is about the factorized form of [[Matrix sensing (definition)|matrix sensing]], the model of [[Matrix factorization regression]]. Fix a measurement operator $\mathcal{A}$ and measurements $v = \mathcal{A}(Z^\star)$ of a planted positive semidefinite target $Z^\star$ of rank $r_\star$, and run [[Gradient flow (definition)|gradient flow]] on

$$G(U) = \frac{1}{8}\lVert \mathcal{A}(UU^\top) - v \rVert^2, \qquad U \in \mathbb{R}^{D \times r},$$

from an initial factor $U_0$. A limit point $U_\infty$ is an **interpolant** when $\mathcal{A}(U_\infty U_\infty^\top) = v$, that is, when its product has zero training error. The question is:

> For which pairs $(\mathcal{A}, v)$ do there exist two initializations $U_0$ and $U_0'$ with the same Frobenius norm, $\lVert U_0 \rVert_{\mathrm{F}} = \lVert U_0' \rVert_{\mathrm{F}}$, such that gradient flow from both converges to interpolants $U_\infty$ and $U_\infty'$ whose products have different ranks, $\operatorname{rank}(U_\infty U_\infty^\top) \ne \operatorname{rank}(U_\infty' U_\infty'^\top)$?

This page reads *norm* as the Frobenius norm of the factor, the norm compared in Example 1.1 of [[eftekhari2020limitations]]; another norm would have to be named. The two initializations need not have different ranks themselves, though the motivating comparison of [[eftekhari2020limitations]] is between a low-rank and a high-rank initialization of equal norm. A complete answer would also have to say whether the gradient flow limits are assumed to exist, and whether the interpolants are required to be stable or global minimizers.

## What is known

One constraint holds for every matrix sensing instance with symmetric measurement matrices and every initialization: gradient flow on the factorized objective cannot increase the rank of the factor.

![[Gradient flow on a matrix factorization cannot increase the rank of its factor]]

Consequently, if the initialization has rank $r_0$, every limit point has rank at most $r_0$.

In the positive direction, a low-rank initialization in a capture neighborhood of the zero-training-error set is proved to recover the planted matrix, up to an infinitesimal error, under a restricted injectivity condition on the operator.

![[Low-rank initialization in a capture neighborhood recovers the planted matrix in matrix sensing]]

The theorem needs the target to be bounded and positive semidefinite, the measurement operator to be injective on positive semidefinite matrices of rank at most twice the initialization rank, the zero-training-error set to be regular, and the initialization to lie in a capture neighborhood defined by a bound on the initial training error, test error or distance to that set. Under these conditions the limit product is infinitesimally close to the target, and the factor's rank is bounded by the initialization rank. The source notes that a generic Gaussian operator satisfies the restricted injectivity condition once $k = \Omega(\operatorname{rank}(U_0) D \log D)$, so a limited measurement budget forces a low-rank initialization ([[eftekhari2020limitations]], Remark 3.6). The theorem says nothing about an initialization outside the capture neighborhood, nor about comparing two initializations of equal norm.

The numerical comparison of the same source holds the initialization norm fixed and varies the initialization rank.

![[At equal initialization norm a low-rank initialization reaches a smaller test error in matrix sensing]]

At each of the three Frobenius norms $10^{-3}$, $1$ and $10^{3}$, the low-rank initialization reaches a smaller test error than the high-rank initialization of the same norm, and at norm $1$ the high-rank initialization is reported not to be implicitly biased towards the planted matrix.

That a single operator can have interpolants of different ranks, and that gradient flow can select one of them, is proved on a matrix completion instance in the work on greedy low-rank learning.

![[Gradient flow on a matrix factorization follows greedy low-rank learning and can miss the minimum nuclear norm solution]]

Example 5.9 of [[li2021towards]] constructs a $4$-by-$4$ matrix completion problem with observed entries $\Omega = \{(1,3), (1,4), (2,3), (3,1), (3,2), (4,1)\}$. It has a rank-$1$ interpolant whose nuclear norm is larger than that of the rank-$2$ minimum-nuclear-norm interpolant, and gradient flow with infinitesimal initialization converges to the rank-$1$ interpolant. The operator therefore has interpolants of different ranks, and one initialization family selects the lower-rank one. The statement is about an initialization that converges to zero with positive alignment with the top eigenvector of the negative gradient at the origin, not about two fixed initializations of the same norm, and the general equivalence between gradient flow and Greedy Low-Rank Learning is proved under regularity conditions the source leaves to future work to justify.

For commuting measurement matrices, the vanishing initialization limit has a different characterization: when it exists and fits the measurements, it minimizes the nuclear norm.

![[Factorized gradient flow converges to the minimum nuclear norm solution for commuting measurements]]

This theorem is for gradient flow from an identity initialization sent to zero, not for a fixed nonzero initialization.

For matrix sensing under the restricted isometry property, gradient descent from a small initialization has a complete rank-by-rank description.

![[Small-initialization gradient descent in matrix sensing visits the best rank-s solutions in increasing order]]

With a sufficiently small step size, an initialization whose scale goes to zero, and an alignment condition on the initialization direction, gradient descent visits the best rank-$s$ positive semidefinite solution for $s = 1, 2, \dots, \min(\hat r, r_\star)$ in order. When the factorization dimension $\hat r$ is at most $r_\star$, the limit is the best rank-$\hat r$ solution. When $\hat r \ge r_\star$, the best rank-$r_\star$ solution is the ground truth, and Theorem 4.1 reaches it within the stated error at the time associated with rank $r_\star$. Thus in the vanishing-scale regime the selected rank is governed by the factorization dimension and the target rank. The theorem is for gradient descent with a small positive step size rather than gradient flow at a fixed initialization, and it does not compare two initializations of equal norm.

## What a solution would have to show

A solution would settle the question for a named class of matrix sensing operators, in one of two forms.

The negative form: a theorem that for a named class of operators and targets — for instance operators with a stated restricted injectivity or isometry property, or operators with enough measurements — any two initializations of the same Frobenius norm whose gradient flow limits exist and fit the measurements have limits of the same rank. The rank-invariance lemma and the capture theorem above are partial steps of this kind: the lemma bounds the limit rank by the initialization rank, and the capture theorem shows that a low-rank initialization in the capture neighborhood reaches the target.

The positive form: an explicit operator $\mathcal{A}$ and target $Z^\star$ together with two initializations $U_0, U_0'$ of the same Frobenius norm whose gradient flow limits both interpolate the measurements and have provably different ranks. The matrix completion instance of [[li2021towards]] shows that one operator can have interpolants of different ranks and that one infinitesimal initialization selects the rank-$1$ one, but it does not exhibit two fixed initializations of equal norm that select different ranks. The numerical example of [[eftekhari2020limitations]] compares equal-norm initializations of different ranks, but reports test error rather than the rank of each limit, and runs gradient descent at a fixed step size on one fixed instance. A proof of the positive form would have to give the two limits, or bound their ranks apart, and would have to show that the same operator admits both.

## Approaches tried

The initialization-rank approach. [[eftekhari2020limitations]] isolates the initialization rank by comparing low-rank and high-rank initializations of equal Frobenius norm, proves that the factor rank cannot increase under gradient flow (Lemma C.1), and proves a capture theorem for low-rank initializations in a neighborhood of the zero-training-error set (Theorem 3.2). The paper also notes that the restricted injectivity condition of its theorem requires $\operatorname{rank}(U_0) = O(k/(D \log D))$ for generic Gaussian operators, and proposes an adaptive restart heuristic that lowers the initialization rank and norm when training converges too quickly (Section 5). It went as far as a numerical comparison of test error at fixed norm and a capture theorem for low-rank starts. It stopped at the capture neighborhood, did not measure the rank of the high-rank limit, and did not prove that two equal-norm initializations reach interpolants of different ranks.

The greedy low-rank approach. [[li2021towards]] replaces the norm picture with a rank-by-rank process: gradient flow with infinitesimal initialization follows Greedy Low-Rank Learning, and the constructed matrix completion example shows that the rank-1 limit need not minimize the nuclear norm. This gives an operator with interpolants of different ranks and identifies the rank selected by one vanishing initialization. It stopped at infinitesimal initializations and regularity conditions (a unique top eigenvalue at the origin, local analyticity and boundedness of the first phase), and it did not compare fixed equal-norm initializations.

The incremental-learning approach. [[jin2023understanding]] analyzes gradient descent on matrix sensing under the restricted isometry property with a small step size and an initialization scale going to zero. It proves that gradient descent visits the best rank-$s$ solutions in increasing order and converges to the best rank-$\hat r$ solution in the under-parameterized regime. It went as far as a complete rank-by-rank trajectory analysis for vanishing initialization and gave experiments at $D = 50$, $r_\star = 5$ and several initialization scales. It stopped at the vanishing-scale limit, the small-step-size and alignment assumptions, and a very small restricted isometry constant; it does not address fixed-norm initializations or the same-norm comparison.

The norm-based approach. The question of whether the vanishing initialization limit minimizes the nuclear norm is surveyed in [[Implicit bias in matrix factorization]]. It was proved for commuting measurement matrices above, and the matrix completion counterexample of [[li2021towards]] refutes the general nuclear-norm conjecture. The norm view does not answer the same-norm question: the limit can be a minimum nuclear norm solution of rank greater than one, and nothing in the commuting theorem compares the ranks selected by two equal-norm initializations.

## Evidence and limits

The evidence is of three kinds. The rank-invariance lemma and the capture theorem of [[eftekhari2020limitations]] are proofs for gradient flow under their stated conditions; the comparison of low-rank and high-rank initializations at equal norm is a numerical experiment on one fixed instance with three trials per curve; the greedy low-rank result of [[li2021towards]] is a proof for infinitesimal initializations under regularity conditions, with Example 5.9 as a concrete operator; the incremental-learning result of [[jin2023understanding]] is a proof for gradient descent with small step size and vanishing initialization scale; and the commuting-measurement theorem above is a proof for identity initialization at vanishing scale. None of the sources states the same-norm rank-selection question as a conjecture, and none gives a characterization of the operators for which the answer is positive.

No figure illustrates this page: none of the figures of `dlt figures` plots the rank of the gradient flow limit against the initialization rank or norm for matrix sensing, and a figure showing what no cited statement says would be original research.
