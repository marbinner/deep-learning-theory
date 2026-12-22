---
type: result
summary: At leading orders in the learning rate, an infinitely wide and deep residual network has after two gradient steps the output of training with its initial tangent kernel, and after three steps it does not.
rigor: heuristic
provenance: published
source: "[[narovlansky2026early]]"
locator: "Sections 3 to 5, Eqs. (3.8), (4.1) and (5.2)"
assumes: ["[[Residual blocks of one weight matrix with the output averaged over the width]]", "[[Independent standard Gaussian entries of the weight matrices]]", "[[A fixed number of gradient descent steps with rates scaled to the depth and the width]]", "[[Squared loss]]", "[[Width and depth to infinity at a fixed training set]]"]
independent-of: [data, target]
uses: ["[[Neural tangent kernel (definition)]]"]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Infinite-depth limits]]"]
review: draft
---

Take a residual network with [[Residual blocks of one weight matrix with the output averaged over the width|one weight matrix in each block and the output averaged over the width]], at output scale $\gamma=1$, with [[Independent standard Gaussian entries of the weight matrices|independent standard Gaussian weights]]. Train it by [[A fixed number of gradient descent steps with rates scaled to the depth and the width|full-batch gradient descent]] on half the mean [[Squared loss|squared loss]] over $n$ examples, with rates $m\tilde\eta_0$ for the first layer, $mL\tilde\eta$ for the blocks and $m\tilde\eta_1$ for the output layer. Let [[Width and depth to infinity at a fixed training set|the width and the depth tend to infinity]].

The output $f_t$ after $t$ steps is computed up to order $t$ in the learning rates. Let $K$ be the [[Neural tangent kernel (definition)|neural tangent kernel]] at initialization, each layer weighted by its learning rate. At any input $x$, with $K(x,X)$ the row of its values at the training inputs and $K=K(X,X)$,

$$f_1(x)=\frac1n K(x,X)\,y+O(\tilde\eta^2),\qquad f_2(x)=\frac2n K(x,X)\,y-\frac{1}{n^2}K(x,X)\,K\,y+O(\tilde\eta^3) .$$

These are the first two steps of training with the kernel held fixed, so the output is linear in the labels $y$. At the third step, to third order, the output is the fixed-kernel value plus a part that is not linear in the labels.

> [!notation]
> - $\tilde\eta$ — the learning rate of the blocks after the factors in the width and the depth are taken out; $\tilde\eta_0$ is that of the first layer and $\tilde\eta_1$ that of the output layer.

```quote
This is a simple result, and in particular it is linear in the labels $y_{\beta}$. In fact, it completely agrees with the NTK regime (2.13) including the numerical coefficients. While this is not surprising for one time step, it is surprising for two steps of learning and is not expected.
```

## Derivation

The source expands the parameters after each step in the learning rates and inserts them into the output (Sections 3 and 4, Appendices A and C). At infinite width the sums over neurons become averages over the initial weights. The output starts at zero, because it is an average over the width of terms with mean zero. At second order the terms that would change the kernel all contain an odd number of factors of the output weights. The law of these weights is symmetric about zero, so the averages vanish. At third order there are terms with an even number of factors, and a direct calculation finds that they do not vanish.

## Remarks

- **How long it holds.** Two steps, in an expansion in the learning rate. The source calculates without error bounds and does not present the result as a theorem. In a simulation the output stays linear in the labels for an early period and then departs from it (Section 4, Figure 2).
- The agreement comes from the symmetry of the output weights. With output weights fixed at one it is lost, and the source's simulation then shows no early period in which the output is linear in the labels (Section 7).
- If one keeps higher orders in the learning rate, the output is not linear in the labels even after one step (Section 5 and Appendix D of the source).
- The source expects the kernel to move during training. The result says that at two steps such a movement does not reach the output at the order that is kept. This is unlike [[The neural tangent kernel stays constant during training in the infinite-width limit]], where the kernel itself stays fixed.
