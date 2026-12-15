---
type: result
summary: "If the logit bounds propagated through a feed-forward network separate the true class from every other class over an l-infinity ball, then every input in the ball is classified as the true label."
rigor: proved
kind: proposition
provenance: published
source: "[[gowal2019effectiveness]]"
locator: "Section 3, Eqs. (3), (5)–(8)"
assumes: ["[[Feedforward network with affine layers and monotone element-wise activations]]"]
independent-of: [data, target, initialization, objective, algorithm, regime]
shows: ["[[Certified robustness (definition)]]"]
quantity: ["[[Certified radius]]"]
uses: ["[[Interval bound propagation]]"]
architectures: ["[[Multilayer perceptron]]", "[[Convolutional networks]]"]
review: draft
---

Let a feed-forward network satisfy [[Feedforward network with affine layers and monotone element-wise activations]], with layers $z^{(l)}=h_l(z^{(l-1)})$ and output $z^{(L)}$ having one coordinate for each class. Fix an input $x$, a label $y$ and a radius $\varepsilon>0$, and let $\underline{z}^{(L)}$ and $\overline{z}^{(L)}$ be the bounds that [[Interval bound propagation]] gives at $x$ and $\varepsilon$. If

$$\overline{z}^{(L)}_k-\underline{z}^{(L)}_y<0 \qquad \text{for every class } k\ne y,$$

then the network classifies every input $x'$ with $\lVert x'-x\rVert_\infty<\varepsilon$ as $y$. Thus the procedure certifies [[Certified robustness (definition)|certified robustness]] at $x$ with [[Certified radius|certified radius]] at least $\varepsilon$.

```quote
We are interested in verifying that neural networks satisfy a specification by generating a proof that this specification holds.
[...]
A network is adversarially robust at a point $x_{0}$ if there is no choice of adversarial perturbation that changes the classification outcome away from the true label $y_{\textrm{true}}$, i.e., $\argmax_{i}z_{K,i}=y_{\textrm{true}}$ for all elements $z_{0}\in\mathcal{X}(x_{0})$.
Formally, we want to verify that for each class $y$:

$$(e_{y}-e_{y_{\textrm{true}}})^{\textsf{T}}z_{K}\leq 0\quad\forall z_{0}\in\mathcal{X}(x_{0})=\{x~|~\|x-x_{0}\|_{\infty}<\epsilon\}$$

(3)

[...] If the optimal value of the above optimization problem is smaller than 0, the specification (2) is satisfied.
[...] Overall, the adversarial specification (3) is upper-bounded by $\overline{z}_{K,y}(\epsilon)-\underline{z}_{K,y_{\textrm{true}}}(\epsilon)$. It corresponds to an upper bound on the worst-case logit difference between the true class $y_{\textrm{true}}$ and any other class $y$.
```

## Proof

The source derives the bound in Section 3. Starting from the box around $x$, interval arithmetic gives coordinate-wise bounds on each activation that contain every reachable value: the affine step of Eq. (6) uses the triangle inequality coordinate by coordinate, and the monotone activation step of Eq. (7) applies the activation to the endpoints. Eq. (8) then bounds the worst-case difference between the logit of any other class and the logit of the true class by $\overline{z}^{(L)}_k-\underline{z}^{(L)}_y$; when this is below zero, Eq. (3) holds for every input in the ball.

## Remarks

- The source writes the perturbation radius as `\epsilon` and the layers as `k=1,\dots,K`; this note writes $\varepsilon$ and $l=1,\dots,L$ in the wiki's notation.
- The bound is sound but incomplete: a network can be robust on the ball and still have a non-negative propagated margin, in which case the procedure does not certify the input. The source notes that IBP is an upper bound on the worst-case violation, so a negative upper bound proves the specification and a non-negative one proves nothing.
