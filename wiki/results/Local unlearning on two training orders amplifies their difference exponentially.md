---
type: result
summary: Two ridge-regression models trained on the same two datasets in opposite orders, unlearned by the same gradient-ascent steps on a forget set, have predictions whose average squared distance grows exponentially in the number of steps.
rigor: proved
kind: theorem
provenance: published
source: "[[yu2025impossibility]]"
locator: "Theorem 3.1"
assumes: ["[[Training set drawn independently from the data distribution]]", "[[Two-stage ridge training with a proximal penalty]]", "[[Gradient ascent on the forget set]]", "[[Least squares labels from a continuous distribution]]", "[[Zero initialization]]"]
independent-of: [regime]
quantity: ["[[Prediction distance]]"]
about: ["[[Cost of repeated deletions]]"]
models: ["[[Linear regression]]"]
review: draft
---

Consider the [[Two-stage ridge training with a proximal penalty|two-stage ridge training]] of [[yu2025impossibility]]: two datasets $S_A$ and $S_B$ whose inputs are drawn independently from different continuous distributions, each stage fitting its dataset with the squared loss plus a ridge penalty towards the previous iterate, and the two models $\theta_{AB}$ and $\theta_{BA}$ trained from the same initialization $\theta_0 = 0$ in the two orders. Let the forget set $S_U$ have $k$ examples whose inputs have full row rank — the source's proof assumes these inputs are i.i.d. from an absolutely continuous distribution and need not be independent of the stage data — and let the two models be unlearned from it by [[gradient ascent on the forget set]] with step size $\eta > 0$. Let $\Delta\theta_t$ be the difference of the two weight vectors after $t$ steps and let

$$\rho_\star = \frac{\langle P_U \Delta\theta_0, M_U P_U \Delta\theta_0 \rangle}{\lVert P_U \Delta\theta_0 \rVert^2}, \qquad \sigma_U = \sigma_{\min}(X_{\mathrm{test}} P_U),$$

where $P_U$ is the projection onto the row space of the forget inputs and $M_U = (2\eta/k) X_U^\top X_U$. Then $\sigma_{\min}(X_{\mathrm{test}} P_U) > 0$ almost surely, and there is a $t_0$ such that for every $t \ge \max(t_0, 0)$ the [[prediction distance]] between the two models on a test set $X_{\mathrm{test}}$ of $m \ge k$ i.i.d. rows from a continuous distribution, assumed independent of the forget set (Lemma C.4 of the source), satisfies

$$\mathrm{distance}\left(\theta_{AB}^{(t)}, \theta_{BA}^{(t)}\right) \ge \frac{\sigma_{\min}(X_{\mathrm{test}} P_U)^2 \lVert P_U \Delta\theta_0 \rVert^2}{4m} (1 + \rho_\star)^{2t}.$$

The two models thus diverge exponentially in the number of unlearning steps, unless their initial difference lies in the null space of the forget projection, which happens with probability zero (Lemma C.1 and Lemma C.2 of the source).

> [!notation]
> - $\Delta\theta_0$ — the difference of the two models' parameters before unlearning, $\theta_{AB} - \theta_{BA}$.
> - $P_U$ — the orthogonal projection onto the row space of the forget inputs $X_U$, $P_U = X_U^\top (X_U X_U^\top)^{-1} X_U$.
> - $M_U$ — twice the step size over the forget count times the Gram matrix of the forget inputs, $M_U = (2\eta/k) X_U^\top X_U$.
> - $\rho_\star$ — the Rayleigh quotient of $M_U$ on the forget-space part of $\Delta\theta_0$, as displayed above.
> - $\sigma_{\min}$ — the smallest singular value of a matrix; $\sigma_{\min}(X_{\mathrm{test}} P_U)$ is that of the test inputs composed with the forget projection.

```quote
Let $\theta_{AB},\theta_{BA}\in\mathbb{R}^{d}$ be the outcome of two-stage ridge-regression training, given by Equation (1). [...] Models $\theta_{AB}$ and $\theta_{BA}$ unlearn $S_{U}$ using gradient ascent with step size $\eta>0$. Let $\Delta\theta_{0}:=\theta_{AB}-\theta_{BA}$ be the initial weight difference before unlearning, and $\Delta\theta_{t}$ be the model weight difference after $t$ gradient ascent steps. Define $M_{U}:=2\eta/k\,X_{U}^{\top}X_{U}$ and projection $P_{U}:=X_{U}^{\top}(X_{U}X_{U}^{\top})^{-1}X_{U}$. [...] Then $\sigma_{U}>0$, and there exists constant $t_{0}\in\mathbb{Z}$ such that for all $t\geq\max(t_{0},0)$, the RE distance in Def. 2.1 measured on $X_{\operatorname{test}}$ satisfies

$d\left(\theta_{AB}^{(t)},\theta_{BA}^{(t)}\right)\;\geq\;{{\sigma_{U}^{2}\|P_{U}\Delta\theta_{0}\|_{2}^{2}\over 4m}}\,(1+\rho_{\star})^{2t}.$
```

## Proof

In the source: Lemma 3.2 shows the weight difference evolves as $\Delta\theta_t = (I + M_U)^t \Delta\theta_0$; the proof of Theorem 3.1 in Appendix C splits $\Delta\theta_0$ into its parts along and orthogonal to the forget span, lower-bounds the growing part by Jensen's inequality in the eigenbasis of $M_U$, and controls the constant part by the test-set visibility Lemma C.4.

## Remarks

- The source writes the prediction distance with the letter `d` as the average over the test set of the squared $\ell_2$ distance of the two models' predictions; this wiki calls it the [[prediction distance]] and writes it $\mathrm{distance}$, because the letter `d` is the input dimension here. The source writes $\sigma_U$ for the smallest singular value of $X_{\mathrm{test}} P_U$; this note writes $\sigma_{\min}$, because $\sigma$ is the label noise.
- $\rho_\star$ is positive because $M_U$ is positive semi-definite and $P_U \Delta\theta_0 \ne 0$ almost surely, so the bound grows in $t$; its rate is the step size $\eta$ times the largest eigenvalues of the forget Gram matrix that carry the initial difference.
- The statement is for gradient ascent. The source's experiments show the same path-dependent divergence for the NPO and SimNPO objectives, empirically.
- The source's Appendix C states two conditions its proof uses beyond the theorem's own hypotheses: the forget inputs are i.i.d. from an absolutely continuous distribution and need not be independent of the stage data, and the test set is independent of the forget set (Lemma C.4). Both are recorded in the statement above.
