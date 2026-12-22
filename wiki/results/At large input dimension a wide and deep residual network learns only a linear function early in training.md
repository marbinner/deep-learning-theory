---
type: result
summary: After few gradient steps, the parts of the output of an infinitely wide and deep residual network that are not linear in the input are suppressed by powers of the inverse input dimension, even with unlimited examples.
rigor: heuristic
provenance: published
source: "[[narovlansky2026early]]"
locator: "Section 6"
assumes: ["[[Residual blocks of one weight matrix with the output averaged over the width]]", "[[Independent standard Gaussian entries of the weight matrices]]", "[[A fixed number of gradient descent steps with rates scaled to the depth and the width]]", "[[Squared loss]]", "[[Isotropic Gaussian covariates]]", "[[Target with constant, linear and higher parts of order one along fixed directions]]", "[[Sample size and then input dimension to infinity after the width and the depth]]"]
uses: ["[[Neural tangent kernel (definition)]]"]
proof-uses: ["[[After two gradient steps a wide and deep residual network has the output of training with its initial neural tangent kernel]]"]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Infinite-depth limits]]", "[[Simplicity-to-complexity learning order]]"]
review: draft
---

Take the network of [[After two gradient steps a wide and deep residual network has the output of training with its initial neural tangent kernel]], with [[Residual blocks of one weight matrix with the output averaged over the width|one matrix in each block]] and [[Independent standard Gaussian entries of the weight matrices|standard Gaussian weights]], and train it by [[A fixed number of gradient descent steps with rates scaled to the depth and the width|full-batch gradient descent]] on the [[Squared loss|squared loss]]. The inputs are [[Isotropic Gaussian covariates|standard Gaussian vectors]], and the [[Target with constant, linear and higher parts of order one along fixed directions|target]] is $f^\star(x)=y_0+v_1^\top x+(v_2^\top x)^2+\cdots$ with unit vectors $v_1$, $v_2$. Let [[Sample size and then input dimension to infinity after the width and the depth|the width and the depth, then the number of examples, and last the input dimension $d$]] tend to infinity.

After a fixed small number of steps, the monomials of higher degree in $x$ appear in the output with more and more powers of $1/d$. What is learned at leading order depends on the activation.

- If the activation has mean zero under the standard normal distribution, and the output scale is $\gamma=\sqrt d$ with the other rates independent of $d$, the leading part of the output is a multiple of the linear part $v_1^\top x$ of the target. All higher monomials are suppressed by powers of $1/d$.
- If the activation has a nonzero mean, with $\gamma=1$, the leading part of the output is the constant part of the target, up to a factor, and the linear and all higher parts are suppressed.

> [!notation]
> - $y_0$ — the constant part of the target.
> - $v_1$, $v_2$ — the unit vectors along which the linear and the quadratic part of the target vary.

```quote
The diagrammatic method shows that in any case, higher monomials in $x_{\alpha}$ appear in $f_{\alpha}$ suppressed by more and more powers of $N_{0}$. Even though for any finite $N_{0}$ we learn a nonlinear function, we do it inefficiently at any finite time step when $N_{0}$ is large.
```

## Derivation

The source writes the output after a few steps as a sum over chains of training examples. Each term is a product of normalized inner products $x^\top x'/d$ of the inputs, of labels and of learning rates. With infinitely many examples the sums become Gaussian averages, and each term is a diagram whose power of $1/d$ is read off by counting inner products and closed loops. A term that is linear in the input needs the fewest inner products. Each further power of the input needs more of them, and no loop makes up for it. The structure is derived from the calculation for up to three steps.

## Remarks

- **How long it holds.** A small, fixed number of steps. The source conjectures that the structure stays the same at every step number and gives an argument, not a proof (Sections 1 and 6).
- The number of examples is taken to infinity before the input dimension, so the network does not lack data. What is limited is the number of steps, at rates that do not grow with $d$ beyond what the statement says.
- In a simulation with a linear plus quadratic target and a centred ReLU, the source measures $|f(2x)+f(0)-2f(x)|$, which vanishes for a linear function plus a constant, at late times. It falls as $d$ grows, with a power near $-1$. The source takes the power only as suggestive (Section 6, Figure 1).
- The source concludes that mean-field limits of residual networks may be too rigid at large input dimension to serve as models of feature learning. It proposes this for its own order of limits. A network whose training time, sample size or width grows together with $d$ is outside the calculation.
