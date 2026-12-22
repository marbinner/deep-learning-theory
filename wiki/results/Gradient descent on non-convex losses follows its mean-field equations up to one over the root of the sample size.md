---
type: result
summary: "For a fixed number of steps of gradient descent or SGD on a smooth, possibly non-convex loss of one weight vector, correlations and responses are within order one over the root of the sample size of the mean-field values."
rigor: proved
kind: theorem
provenance: published
source: "[[bosch2026frozen]]"
locator: "Theorems 7.5 and 7.10"
assumes: ["[[Isotropic Gaussian covariates]]", "[[Labels and initial weights independent of the data matrix]]", "[[Loss and penalty with bounded second to fourth derivatives]]", "[[Proportional growth of the sample and the input dimension]]", "[[A fixed number of gradient steps as the dimension grows]]", "[[Linear predictor]]"]
uses: ["[[Gradient descent (definition)]]", "[[Stochastic gradient descent (definition)]]"]
frameworks: ["[[Dynamical mean-field theory]]", "[[Convex Gaussian min-max theorem]]"]
models: ["[[Generalized linear model]]", "[[Linear regression]]"]
about: ["[[Effective dynamics of summary statistics]]"]
review: draft
---

Minimize $\sum_{i=1}^n \ell(x_i^\top w; y_i) + \sum_{j=1}^p r(w_j)$ over one weight vector $w \in \mathbb{R}^p$ by $t_0$ steps of gradient descent with learning rate $\eta$. Write $w_{j,t}$ for its coordinate $j$ after $t$ steps. The entries of the inputs are Gaussian with variance $1/p$. The numbers $t_0$ and $\eta$ and the ratio $n/p$ are fixed as $n$ and $p$ grow. Suppose also that the derivative of the loss in the prediction changes at a bounded rate with the label. Then:

- the empirical distribution over the coordinates of the path $(w_{j,0}, \dots, w_{j,t_0})$ converges in Wasserstein-2 distance to the law of the mean-field process;
- the correlation functions and the response functions of the run differ from those of the mean-field process by $O(n^{-1/2})$;
- finitely many coordinates become independent in the limit.

The same holds for SGD that uses, at each step, a batch of a fixed fraction of the examples, drawn independently of the inputs, the labels and the start. The third point then also asks that the batches treat all examples alike in law. The constants depend on the number of steps.

```quote
In particular the empirical law of single-coordinate trajectories $(w_{j,0},\dots,w_{j,M})$ converges in $W_{2}$ to the law of the DMFT process of Lemma 7.2 at $s=0$, the empirical correlation and response functions converge to $(Q,\chi^{0})$ at rate $n^{-1/2}$, and finitely many coordinates become asymptotically independent.
```

> [!notation]
> - $r$ — the penalty on one weight.
> - $t_0$ — the number of gradient steps, fixed as the dimension grows.

## Proof

Sections 4 to 7 of the source. The whole run is written as the stationary point of one function of all steps, in which the data matrix appears only in a bilinear term. A path of functions connects it with one in which the rows are decoupled and the matrix is replaced by independent Gaussian vectors with the mean-field covariance. Integration by parts bounds the derivative along the path. For a non-convex loss the order of the steps in time takes the place of convexity.

## Remarks

- **How long it covers.** A fixed number of steps, but with a rate. [[Once gradient descent enters a strongly convex region its mean-field equations describe all later times]] gives a condition under which all later times are covered.
- **What is not covered.** Labels that depend on the inputs through a non-linear function of a teacher (Section 11.2). Phase retrieval and other single-index targets are therefore outside, although the loss may be non-convex. The non-convexity can come from the penalty or from a robust loss.
- The author states that every theorem, lemma, proposition and corollary of the paper is formalized in the proof assistant Lean 4, and discloses that language models were used extensively. This wiki has not checked the formal proofs.
- The equations themselves were proved before for related algorithms by other methods; the source gives the references (Remark 7.6). It also extends the statement to gradient flow over a bounded time, by an argument in the same remark.
