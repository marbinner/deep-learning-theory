---
type: result
summary: In the shared-covariance Gaussian binary task, the optimal robust error is the standard Gaussian tail at the solution of a convex program, and a linear classifier attains it.
rigor: proved
kind: theorem
provenance: published
source: "[[bhagoji2019lower]]"
locator: "Theorem 2 and Definition 3, Section 4"
assumes: ["[[Gaussian class conditionals with a shared covariance]]"]
uses: ["[[Adversarial transport cost between class conditionals]]", "[[Robust classification error]]"]
independent-of: [algorithm, architecture, initialization, objective, regime]
quantity: ["[[Robust classification error]]"]
models: ["[[Gaussian mixture classification]]"]
review: draft
---

Let the task have [[Gaussian class conditionals with a shared covariance|shared-covariance Gaussian class conditionals]] with class mean $\mu$ and covariance $\Gamma$, and let the adversary replace an input $x$ by any input in $x+r\mathcal{K}$, where $\mathcal{K}\subset\mathbb{R}^d$ is closed, convex, absorbing and origin-symmetric and $r\ge0$ is the adversarial budget. Write

$$\lVert a\rVert_\Gamma=\sqrt{a^\top\Gamma^{-1}a},\qquad \lVert v\rVert_{\mathcal{K}}=\inf\{t\ge0:v\in t\mathcal{K}\},$$

and let $\alpha^\star(r,\mu)$ be the solution of the convex program

$$\min_{(a,v,\alpha)\in\mathbb{R}^{2d+1}}\alpha\quad\text{subject to}\quad \lVert a\rVert_\Gamma\le\alpha,\quad \lVert v\rVert_{\mathcal{K}}\le r,\quad a+v=\mu.$$

Then the least [[Robust classification error|robust classification error]] is

$$\inf_h\beta(h)=Q\bigl(\alpha^\star(r,\mu)\bigr),$$

where $Q$ is the complementary cumulative distribution function of the standard normal distribution, and a linear classifier $\operatorname{sign}(w^\top x)$ attains the infimum for a weight vector $w$ given by the solution.

> [!notation]
> - $\mu$ — the class mean vector, with the class means at $\mu$ and $-\mu$.
> - $\Gamma$ — the positive-definite covariance shared by the two class-conditional Gaussians.
> - $r$ — the adversarial budget; the source writes it `beta`, which this wiki uses for robust error.
> - $\mathcal{K}$ — the closed, convex, absorbing and origin-symmetric set whose $r$-multiple is the perturbation set; the source writes it `\mathcal{B}`.
> - $a$ and $v$ — the two vectors of the decomposition of the class mean in the convex program; the source writes them `y` and `z`.
> - $\alpha$ — the bound on the covariance norm of the vector $a$ in the convex program.
> - $\alpha^\star(r,\mu)$ — the optimal value of the convex program.
> - $Q$ — the complementary cumulative distribution function of the standard normal distribution.
> - $\operatorname{sign}$ — the sign function.

```quote
We first define the following convex optimization problem in order to state Theorem 2.
In the proof of Theorem 2, it will become clear how it arises.

#### Definition 3 .

Let $\alpha^{*}(\beta,\mu)$ be the solution to the following convex optimization problem:

$$(z,y,\alpha)\in\mathbb{R}^{d+d+1}\quad\quad\min\alpha\quad\quad\text{s.t.}\quad\|y\|_{\Sigma}\leq\alpha\quad\quad\|z\|_{\mathcal{B}}\leq\beta\quad\quad z+y=\mu$$

(4)

where we use the seminorms $\|y\|_{\Sigma}=\sqrt{y^{\top}\Sigma^{-1}y}$ and $\|z\|_{\mathcal{B}}=\inf\{\beta:z\in\beta\mathcal{B}\}$.

#### Theorem 2 .

Let $N(x)=x+\beta\mathcal{B}$. Then $(C_{N}\circ C_{N}^{\top})(\mathcal{N}(\mu,\Sigma),\mathcal{N}(-\mu,\Sigma))=1-2Q(\alpha^{*}(\beta,\mu))$, where $Q$ is the complementary cumulative distribution function for $\mathcal{N}(0,1)$.
```

## Proof

In the source, Section 4 and Appendix B. The proof bounds the transport cost from above by translate-and-pair couplings, which translate one class by $v$ and the other by $-v$ and couple the remaining overlap by total variation; the resulting bound is optimized over $v$ in the perturbation ball. The matching lower bound comes from linear classifiers of the form $\operatorname{sign}(w^\top x)$, whose worst-case correct-classification region is a halfspace; the source's Lemma 1 supplies a weight vector making the lower bound equal the upper bound. The transport identity of [[The optimal robust error of a balanced binary task is half one minus its adversarial transport cost]] then converts the transport cost into the optimal robust error.

## Remarks

- The source writes the budget as `beta`, the perturbation unit set as `\mathcal{B}` and the covariance seminorm as `\| . \|_\Sigma`; this note writes $r$, $\mathcal{K}$ and $\lVert\cdot\rVert_\Gamma$. The optimal transport cost is $1-2Q(\alpha^\star(r,\mu))$, so the least robust error is $Q(\alpha^\star(r,\mu))$, as the source's Figure 2 caption states.
- The convex program splits the class mean $\mu$ into a part $a$ measured in the covariance geometry and a part $v$ that can be absorbed by the adversarial ball of radius $r$. The optimal robust error is the Gaussian tail at the norm of the part $a$ that remains after paying the adversarial budget.
- The class-conditional distributions are Gaussian with a common covariance; the theorem does not cover unequal covariances or non-Gaussian class conditionals, which the source lists as future work. The isotropic [[Gaussian model of robust classification]] is the special case of this task with covariance a scalar multiple of $I_d$.
