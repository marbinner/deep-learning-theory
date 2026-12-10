---
type: result
summary: In the multi-class teacher-student perceptron, the high-dimensional generalisation error of ridge-regularised empirical risk minimisation depends only on the student-teacher, student-self and teacher-self overlaps.
rigor: proved
kind: corollary
provenance: published
source: "[[cornacchia2022learning]]"
locator: "Corollary 2.2"
models: ["[[Teacher-student setup]]"]
assumes: ["[[Isotropic Gaussian covariates]]", "[[Teacher-student setup (definition)]]", "[[Convex loss with a strongly convex ridge penalty]]", "[[Exact minimizer of the training objective]]", "[[Linear predictor]]", "[[Proportional asymptotics]]"]
independent-of: [initialization]
review: draft
---

Let the inputs be standard Gaussian in $\mathbb{R}^d$, and let a teacher matrix $W^\star \in \mathbb{R}^{d \times k}$ label each input with the class of its largest teacher field. Draw $n$ such examples, fit a student matrix $\hat W \in \mathbb{R}^{d \times k}$ as the exact minimiser of a convex loss over the sample plus a strongly convex ridge penalty, and let $n, d \to \infty$ with $n/d$ fixed. Then the student's generalisation error on a fresh input, the probability that it assigns a class other than the teacher's, converges to a quantity that depends on the fitted student and the teacher only through the three overlap matrices

$$\frac{1}{d}\hat W^\top W^\star, \quad \frac{1}{d}\hat W^\top \hat W \quad \text{and} \quad \frac{1}{d}{W^\star}^\top W^\star,$$

where the first two are evaluated at the solution of a system of self-consistent equations that the loss and the penalty fix, and the third is fixed by the teacher. In particular, two estimators with the same overlaps have the same asymptotic error.

```quote
In the high-dimensional limit the asymptotic generalisation error associated to the ERM estimator (2) can be expressed only as a function of the parameters $(\bm{m},\bm{q})$ obtained by solving the self-consistent equations (10):

$$\varepsilon_{\rm gen}=\mathbb{P}_{(\bm{\nu},\bm{\mu})\sim\mathcal{N}(\bm{0},\bm{\Sigma})}\left(\phi_{\rm out}(\bm{\mu})\neq\phi_{\rm out}(\bm{\nu})\right),$$

(18)

where $\bm{\Sigma}=\begin{bmatrix}\bm{Q}^{*}&\bm{m}\\ \bm{m}&\bm{q}\end{bmatrix}$.
```

> [!notation]
> - $\varepsilon_{\mathrm{gen}}$ — the generalisation error of the student perceptron: the probability that it assigns a fresh input a class other than the teacher's.

## Proof

The source proves the asymptotic Gaussianity of the local fields of the estimator by an approximate message passing argument (Theorem 2.1), under its assumptions (A1)–(A3): the convexity and regularity of the loss and penalty, the proportional growth of $n$ and $d$, and sub-Gaussian rows of $W^\star$. The corollary then observes that the misclassification indicator is a pseudo-Lipschitz function of the local fields, so its expectation is a function of their joint covariance, which is the matrix assembled from the teacher-student overlap, the student self-overlap and the teacher self-overlap.

## Remarks

- The source writes the teacher-student overlap matrix as `m`, the student self-overlap as `q` and the teacher self-overlap as `Q*`; this note writes the matrices out in full, because $m$ is the width in this wiki.
- The teacher is a multi-class perceptron, whose weights are independent sub-Gaussian rows, and the student has the same single-layer form. The result is therefore about a single-layer teacher and student, which this note names through the model system and not as an architecture.
- The statement is about the limit in which $n$ and $d$ grow together with $n/d$ fixed; [[Proportional asymptotics]] records that condition. The note writes the ratio as $n/d$ rather than $\alpha$ — the source's symbol for it — because the condition uses `α` for the sample complexity $n/d^2$ of a different, quadratic-growth limit, and the two-layer learning-dynamics theorem embedded by the page on the teacher-student setup uses `α` for its scaled time. The conflict between those two inherited meanings of `α` is a pre-existing issue in the wiki, not a claim of this result.
- The paper obtains the analogous statement for the Bayes-optimal estimator from an extremisation of the free entropy, and in that case the error depends on the student self-overlap alone (Eq. (19)). The paper calls this the optimal information-theoretic performance, and compares the error of empirical risk minimisation with it rather than claiming that the two agree.
- The generalisation error is a misclassification rate, not the squared difference between the student and teacher outputs that [[Teacher-student generalisation error|the teacher-student generalisation error]] measures. The two are different quantities: a small squared difference between outputs does not guarantee that every input keeps its class, and a zero misclassification rate does not make the squared difference zero.

## See also

- [[Teacher-student setup]] — the model system this result is stated in.
