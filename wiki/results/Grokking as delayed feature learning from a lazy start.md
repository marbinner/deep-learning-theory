---
type: result
summary: A network that starts in the lazy kernel regime and later learns features can show grokking without weight decay, with the delay controlled by how lazy training is and how well the initial kernel matches the target.
rigor: heuristic
provenance: published
source: "[[kumar2023grokking]]"
locator: "Sections 4, 5 and 6"
about: ["[[Grokking]]"]
review: draft
---

Consider a two-layer perceptron
$$f(x;\theta) = \frac{\alpha}{m}\sum_{j=1}^{m}\varphi(w_j^\top x), \qquad \varphi(h) = h + \frac{\zeta}{2}h^2,$$
trained by gradient descent on the squared loss on $n$ fixed samples, with inputs drawn from an isotropic Gaussian and target $y(x) = \frac12(\beta_\star^\top x)^2$. For a fixed dataset and in the absence of weight decay:

- Increasing the output scale $\alpha$ lengthens the delay between the fall of the training loss and the fall of the test loss; at small $\alpha$ the delay vanishes. In the limit $\alpha \to \infty$ the network stays in the lazy kernel regime and its final test performance is poor, because it corresponds to regression with the initial, misaligned neural tangent kernel.
- Lowering the alignment of the initial neural tangent kernel with the target, by lowering $\zeta$, also lengthens the delay, and can give a lower final test loss because the network is forced to learn features.
- The same control by $\alpha$ is reported on MNIST, where increasing $\alpha$ lengthens grokking, and on a one-layer transformer on modular addition, where lowering $\alpha$ makes grokking vanish.

> [!notation]
> - $\alpha$ — the output scale of the network, which sets how lazy training is.
> - $h$ — the input to the activation function.
> - $\zeta$ — the weight of the quadratic term in the activation.
> - $\beta_\star$ — the direction that the quadratic target depends on.

## Derivation

The paper writes the predictor in terms of the mean of the weights and their second moment matrix, and expands the test risk into three terms: a variance term that compares the total weight variance with the target, a misalignment term between the second moment and $\beta_\star \beta_\star^\top$, and a term that penalises power in linear directions. With a small $\zeta$, the initial neural tangent kernel places little weight on quadratic functions, so a lazy network fits the linear component early and the quadratic structure is left to late feature learning. The first fall of the training loss is the fit of the linear component with no corresponding fall of the test loss; the later fall is the alignment of the second moment with the target. The paper checks the decomposition against the trained network and argues that the same transition from lazy to rich dynamics controls grokking in the other settings it studies.

## Remarks

The result is a proposed mechanism, supported by a derivation in a toy model and by experiments, not a theorem about grokking in general. The source writes `N` for the width and `\epsilon` for the quadratic coefficient. The paper says it does not give a sharp characterization of the sample size or training time at which the transition happens. The example has no weight decay and its parameter norm rises during training, so it is a counterexample to the claim that every instance of grokking comes from a decreasing weight norm.
