---
type: result
summary: At most eight hidden units implement a singleton or triple on recovered coordinates. Without biases, a two-layer ReLU network cannot improve on zero for a pure triple.
rigor: proved
kind: theorem
assumes: ["[[One noisy signed feature from an orthogonal family]]", "[[Squared loss]]", "[[Uniform Boolean inputs]]", "[[Two-layer networks on a rotated Boolean cube]]"]
independent-of: [initialization, algorithm, regime]
quantity: ["[[Fraction of predictable squared loss recovered]]"]
uses: ["[[Fraction of predictable squared loss recovered]]"]
architectures: ["[[Multilayer perceptron]]"]
models: ["[[Sparse parity]]"]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-14"
about: ["[[Sparse parity]]"]
review: draft
---

Use [[Two-layer networks on a rotated Boolean cube|a two-layer network on an orthogonal image of the cube]]. Write $v=A^\top x$ for the latent signs, allowing any permutation and sign choices in a recovered basis. For any real coefficient and any one or three distinct indices, the coefficient times the product of those signs is represented exactly by at most eight hidden units with either cubic activation and no biases or ReLU and hidden biases.

For a [[One noisy signed feature from an orthogonal family|noisy signed target]] whose true feature is a product of three distinct latent coordinates, every **bias-free** two-layer ReLU network, of any finite width, has [[Fraction of predictable squared loss recovered|recovered fraction]] at most zero.

## Proof

**Construction.** Relabel the selected coordinates as the first $r$ signs, where $r=1$ or $3$. For each $u\in\{-1,1\}^r$, take the linear form $z_u=\sum_{j=1}^r u_j v_j$ and sign $h_u=\prod_{j=1}^r u_j$. The linear forms are realizable hidden preactivations because the $v_j$ are linear forms in $x$. Expanding the cubes gives

$$\sum_u h_u z_u^3=
\begin{cases}
2v_1 & r=1,\\
48v_1v_2v_3 & r=3.
\end{cases}$$

For three signs only terms containing all three indices survive summation, with multiplicity six for each of eight choices. For one sign use $v_1^3=v_1$. For the rectified units,

$$\sum_u h_u\max(0,z_u-(r-1))=\prod_{j=1}^r v_j.$$

Exactly the matching pattern has preactivation one after subtracting the bias threshold. All other preactivations are negative. Scale the readout for the desired coefficient.

**Obstruction.** For zero biases the difference $g(x)-g(-x)$ is linear in $x$ since $\max(0,z)-\max(0,-z)=z$. The input law is symmetric. A triple is odd, so its correlation with $g$ equals its correlation with this linear difference divided by two. Each latent coordinate is orthogonal to the triple under uniform signs, and every linear form in $x$ is a linear form in $v$. Thus $\mathbb E[y g(x)]=0$ and the population loss improvement is $-\mathbb E[g(x)^2]/2\le0$. ∎

> [!notation]
> - $z_u$ — hidden linear form for a pattern, with $z$ a scalar activation argument.
> - $r$, $u$, $h_u$ — number of selected signs, candidate sign pattern and its product.

## Remarks

This constructs the predictor returned by a [[On the Boolean cube the third moment finds a hidden linear or cubic feature|third moment search]] once its coordinates are available. Representability gives no guarantee that training all weights by gradient descent will find this predictor.
