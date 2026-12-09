---
type: definition
kind: object
summary: For one singular mode of the input-output correlation matrix, the pair of weight vectors that carry that mode into and out of the hidden layer.
source: "[[saxe2013exact]]"
locator: "Section 1.1"
uses: ["[[Input-output correlation matrix]]", "[[Deep linear network (definition)]]"]
models: ["[[Deep linear network]]"]
review: draft
---

Let a [[deep linear network (definition)|deep linear network]] with $L = 2$ have hidden width $m$ and weight matrices $W^{(1)} \in \mathbb{R}^{m \times d}$ and $W^{(2)} \in \mathbb{R}^{c \times m}$, and let the [[input-output correlation matrix]] have singular value decomposition $C = \sum_\alpha s_\alpha u_\alpha v_\alpha^\top$. The **connectivity mode** $\alpha$ is the pair of vectors

$$a^\alpha = W^{(1)} v_\alpha \in \mathbb{R}^m , \qquad \beta^\alpha = W^{(2)\top} u_\alpha \in \mathbb{R}^m .$$

Here $a^\alpha$ holds the weights from input direction $v_\alpha$ into the hidden units, and $\beta^\alpha$ holds the weights from the hidden units to output direction $u_\alpha$.

> [!notation]
> - $a^\alpha$ — the vector of weights from input mode $\alpha$ into the hidden units.
> - $\beta^\alpha$ — the vector of weights from the hidden units to output mode $\alpha$.
> - $\rho_\alpha$ — the strength of connectivity mode $\alpha$, the inner product $a^\alpha \cdot \beta^\alpha$.
> - $\gamma$ — a second index over the singular modes.

## Remarks

- The strength of the mode is $\rho_\alpha = a^\alpha \cdot \beta^\alpha = u_\alpha^\top W^{(2)} W^{(1)} v_\alpha$. If $\rho_\alpha = s_\alpha$ for a set of modes and $a^\alpha \cdot \beta^\gamma = 0$ for every $\gamma \neq \alpha$ in that set, the composite map is the truncation of $C$ to those modes; when the hidden width is at least the rank of $C$ and all its modes are in the set, the map is $C$ itself.
- The definition uses that $u_\alpha$ and $v_\alpha$ are unit vectors: $\beta^\alpha$ is the transpose of the row of $W^{(2)}$ that maps the hidden layer to output direction $u_\alpha$.
- [[saxe2013exact]] writes `a^{\alpha}` and `b^{\alpha}` for the two vectors, `a` and `b` for their scalar lengths along a shared direction, and `u` for the product of the lengths, which is the strength of the mode. The letter of the second vector is $\beta$ here because $b$ is the bias of a layer throughout the wiki.
