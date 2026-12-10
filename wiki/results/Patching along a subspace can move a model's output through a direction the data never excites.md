---
type: result
summary: In a three-unit linear network, patching the hidden activation along a direction built from a disconnected and a dormant unit moves the output exactly as patching along the unit that carries the signal.
rigor: proved
kind: proposition
provenance: published
source: "[[makelov2023subspace]]"
locator: "Section 3.3, Eq. (2)"
assumes: ["[[Two-layer linear network (definition)]]"]
independent-of: [data, target, objective, algorithm, regime]
models: ["[[Deep linear network]]"]
explains: ["[[Interpretability illusions]]"]
review: draft
---

Let the [[Two-layer linear network (definition)|two-layer linear network]] have $m = 3$ hidden units and no bias, with weights $1$, $0$ and $1$ on the input for units one, two and three, so that the first and third copy the input and the second is never activated, and with output weights $0$, $2\sqrt{3}$ and $\sqrt{3}$. The definition divides the output by $\sqrt{m} = \sqrt{3}$, so these weights give the output $2h_2 + h_3$; the network computes $f(x) = x$ for every input $x$, and its hidden activation is $h = (x, 0, x)$.

Patch the hidden activation from an input $x'$ into an input $x$ along a unit direction $v$: the patched activation is $h + (v^\top h' - v^\top h)\,v$, where $h'$ is the hidden activation on $x'$. For $v = (e_1 + e_2)/\sqrt{2}$ the patched network outputs $x'$, exactly as patching along $e_3$ does, and this happens although the component of the activation along $e_1$ never reaches the output and no input changes the component along $e_2$. The direction $v$ therefore appears to carry the input through the hidden layer, while each of the two directions it combines carries nothing: the input moves the projection on $v$, and that movement turns on the part of $v$ that the output can see.

```quote
However, patching along the sum of the causally disconnected direction $h_{1}$ and the dormant direction $h_{2}$ represented by the unit vector $\mathbf{v}_{\text{illusory}}=\left(\frac{1}{\sqrt{2}},\frac{1}{\sqrt{2}},0\right)$ has the same effect: using Equation 1, patching from $x^{\prime}$ into $x$ along $\mathbf{v}_{\text{illusory}}$ results in the hidden activation [...] which when multiplied with $\mathbf{w}_{2}$ gives the final output $2\times\frac{x^{\prime}-x}{2}+1\times x=x^{\prime}$.
```

> [!notation]
> - $h$ — the hidden activation of the network, a vector in $\mathbb{R}^{3}$.
> - $e_q$ — the $q$-th standard basis vector of the hidden layer's activation space.
> - $v$ — the unit direction along which the hidden activation is patched.

## Proof

The hidden activation on $x$ is $h = (x, 0, x)$ and on $x'$ it is $h' = (x', 0, x')$. With $v = (1, 1, 0)/\sqrt{2}$ we have $v^\top h = x/\sqrt{2}$ and $v^\top h' = x'/\sqrt{2}$, so the patched activation is

$$h + (v^\top h' - v^\top h)\,v = \left(x, 0, x\right) + \frac{x' - x}{\sqrt{2}}\cdot\frac{1}{\sqrt{2}}\left(1, 1, 0\right) = \left(\frac{x + x'}{2}, \frac{x' - x}{2}, x\right).$$

The output is $\frac{1}{\sqrt{3}}\left(0 \cdot \frac{x + x'}{2} + 2\sqrt{3} \cdot \frac{x' - x}{2} + \sqrt{3} \cdot x\right) = (x' - x) + x = x'$. Patching along $e_3$ replaces the third component, which is $x$, by $x'$, and leaves the output $x'$ as well. The first component of $h$ is multiplied by the output weight $0$, so it never reaches the output; the second component of $h$ is $0$ for every input, so no input moves it.

## Remarks

- The source calls the three directions *causally disconnected*, *dormant* and *faithful* to the computation, and notes that the distinction depends on the basis: a rotation of the hidden layer makes the patched direction the faithful one and turns the other two into a disconnected and a dormant pair. In a real network the corresponding rotation would have to combine activations of different components.
- The [[Two-layer linear network (definition)|definition]] fixes the shape of the network, the $1/\sqrt{m}$ scaling of its output and the wiki's notation. The source's network has no scaling: it writes the input weights as `w_1 = (1, 0, 1)`, the hidden activation as `h` and the output weights as `w_2 = (0, 2, 1)`. This note absorbs the definition's factor into the output weights, which are $\sqrt{3}$ times the source's.
- The statement is the source's distilled example, not a measurement on a trained model. [[Subspace activation patching finds a name-position direction in an MLP layer that does not carry it]] is the same mechanism found in GPT-2 small.
