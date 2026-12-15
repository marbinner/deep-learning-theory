---
type: result
summary: A randomly initialized one-hidden-layer network that fits two nearby inputs with separated labels must move from its initialization by at least the label separation over the input distance, up to a constant depending on the activation.
rigor: proved
kind: theorem
provenance: published
source: "[[li2019gradient]]"
locator: "Theorem 2.3"
assumes: ["[[Squared loss]]", "[[Gaussian initialization of the weights of a single-layer network]]", "[[One-hidden-layer network with a fixed readout]]"]
independent-of: [regime]
uses: ["[[One-hidden-layer network with a fixed readout]]"]
about: ["[[Cost of fitting corrupt labels]]"]
models: ["[[Two-layer network]]"]
review: draft
---

Let $x_1, x_2 \in \mathbb{R}^d$ be two unit-norm inputs within $\varepsilon_0$ of each other, $\lVert x_2 - x_1 \rVert \le \varepsilon_0$, with labels of size at least $\delta$ apart, $|y_2 - y_1| \ge \delta$. Let the model be a [[One-hidden-layer network with a fixed readout]] with $m$ hidden units and $m \ge cd$ for a fixed constant $c$, an activation with $|\varphi'|, |\varphi''| \le \Gamma$, and an initialization $W_0$ with i.i.d. standard normal entries. Then with probability at least $1 - 2\exp(-(m+d)) - 2\exp(-t^2/2)$, every weight matrix $W$ within $c\sqrt m$ of the initialization that fits both labels, $f(W, x_1) = y_1$ and $f(W, x_2) = y_2$, has moved at least

$$\lVert W - W_0 \rVert \ge \frac{\delta}{C \Gamma \varepsilon_0} - \frac{t}{1000}$$

from it, where $C$ is a constant and $t$ a parameter of the statement's probability bound.

> [!notation]
> - $\varepsilon_0$ — the distance between the two inputs, at most the radius of a cluster.
> - $\delta$ — the separation of the two labels.
> - $\Gamma$ — the bound on $|\varphi'|$ and $|\varphi''|$.
> - $C$ — a numerical constant of the statement.
> - $c$ — a numerical constant of the statement, the one that fixes the width.

```quote
Let $\bm{x}_{1},\bm{x}_{2}\in\mathbb{R}^{d}$ be two vectors with unit Euclidean norm obeying $\left\|\bm{x}_{2}-\bm{x}_{1}\right\|_{\ell_{2}}\leq\epsilon_{0}$. Let $f(\bm{W},\bm{x})=\bm{v}^{T}\phi\left(\bm{W}\bm{x}\right)$ where $\bm{v}$ is fixed, $\bm{W}\in\mathbb{R}^{k\times d}$, and $k\geq cd$ with $c>0$ a fixed constant. Assume $\left|\phi^{\prime}\right|,\left|\phi^{\prime\prime}\right|\leq\Gamma$. Let $y_{1}$ and $y_{2}$ be two scalars satisfying $\left|y_{2}-y_{1}\right|\geq\delta$. Suppose $\bm{W}_{0}\overset{\text{i.i.d.}}{\sim}\mathcal{N}(0,1)$. Then, with probability $1-2e^{-(k+d)}-2e^{-\frac{t^{2}}{2}}$, for any $\bm{W}\in\mathbb{R}^{k\times d}$ such that $\left\|\bm{W}-\bm{W}_{0}\right\|_{F}\leq c\sqrt{k}$ and

$\displaystyle f(\bm{W},\bm{x}_{1})=y_{1}\quad\text{and}\quad f(\bm{W},\bm{x}_{2})=y_{2},$

holds, we have $\left\|\bm{W}-\bm{W}_{0}\right\|\geq\frac{\delta}{C\Gamma\varepsilon_{0}}-\frac{t}{1000}$.
```

## Proof

In [[li2019gradient]], Theorem 2.3, proved in Section 8.2.2 of the same paper. The paper's account of the theorem is that two inputs close together with different labels force the network to amplify the small input difference to create a large output difference (Section 2.1); the proof bounds the change of the network's output between the two inputs by the Lipschitz constant $C\Gamma$ times the input distance times $\lVert W - W_0 \rVert$, plus a Gaussian tail term, and solves for $\lVert W - W_0 \rVert$. Lemma 6.1 of the same paper shows that more label corruption within a fixed class requires a model with a larger norm.

## Remarks

- **The source's symbols.** The source writes the width as `k`, the activation as `\phi`, the input distance as `\epsilon_{0}` and the norm of the difference as the Frobenius norm in the hypothesis and the operator norm in the conclusion; this note writes the width $m$ and the activation $\varphi$ and keeps the rest.
- **What it says.** This is the "cost" of the page's question: to fit a corrupted label that sits within $\varepsilon_0$ of a clean example, a network initialized near $W_0$ must travel at least $\delta/(C\Gamma\varepsilon_0)$ up to the tail term in parameter space, so it strays far from the initialization. The source reads it as saying that to overfit a single corrupted label a network must traverse a distance of at least $\delta/\varepsilon_0$ (Section 2.1).
- **What it does not say.** It is a statement about any single pair of inputs and any weights that fit both, not about gradient descent's trajectory; it does not say the trajectory passes through such weights, only that if it does, it has moved far. The bound is on the distance to the initialization, and the source notes the triangular inequality turns it into a bound on the network norm when the initialization is small (Section 6).
- **The companion upper bound.** [[Early stopping predicts the true label near every cluster under constant corruption]] is the other half: within a small neighborhood of the initialization the network predicts the true labels despite the corruption. The source reads its upper and lower bounds together as a gap in the required distance to initialization between generalizing and overfitting (Section 6).