---
type: result
summary: "On Colored MNIST, an empirical-risk-minimization-trained network reaches 87.4% in the training environments and 17.1% where the colour correlation is reversed; invariant risk minimization reaches 70.8% and 66.9%."
rigor: empirical
provenance: published
source: "[[arjovsky2019invariant]]"
locator: "Section 5.2, Table 1"
shows: ["[[Shortcut learning]]"]
uses: ["[[Invariant predictor (definition)]]"]
assumes: ["[[Two training environments with a shared invariant correlation and a varying one]]"]
unreported: [initialization, objective, regime]
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

Train a multilayer perceptron on Colored MNIST — MNIST images coloured red or green so that the colour id differs from the digit's final label with probability $0.2$ in the first training environment and $0.1$ in the second, so that the colour matches the label with probability $0.8$ and $0.9$, and the probability is $0.9$ in the test environment, where the colour matches the label with probability only $0.1$ — with empirical risk minimization, and it reaches $87.4 \pm 0.2\%$ accuracy in the training environments but $17.1 \pm 0.6\%$ in the test environment, below chance: it classifies mainly by colour, the [[Shortcut feature|shortcut]]. Trained with invariant risk minimization on the same data, the same architecture reaches $70.8 \pm 0.9\%$ in the training environments and $66.9 \pm 2.5\%$ in the test environment: it relies less on the colour and generalizes to the reversed correlation. An oracle that ignores the colour by construction reaches $73.5 \pm 0.2\%$ and $73.0 \pm 0.4\%$, so invariant risk minimization recovers most of what the oracle knows.

```quote
Training with ERM returns a model with high accuracy in the training environments but below-chance accuracy in the test environment, since the ERM model classifies mainly based on color. Training with IRM results in a model that performs worse on the training environments, but relies less on the color and hence generalizes better to the test environments. An oracle that ignores color information by construction outperforms IRM only slightly.
```

## Method

Three environments are built from MNIST. A preliminary label $\tilde{y}$ is assigned from the digit: $0$ for digits 0–4 and $1$ for 5–9. The final label $y$ is obtained by flipping $\tilde{y}$ with probability $0.25$. The colour id $c$ is obtained by flipping $y$ with probability $q^e$, which is $0.2$ in the first environment, $0.1$ in the second and $0.9$ in the test one; the image is coloured red if $c = 1$ and green if $c = 0$. Multilayer perceptrons are trained on the two training environments with different objectives; each result is the mean and standard deviation across ten runs.

> [!notation]
> - $\tilde{y}$ — the preliminary label of the image, assigned from the digit before any flipping.
> - $c$ — the colour id of the image: the label flipped with probability $q^e$.
> - $q^e$ — the probability that the colour id differs from the label in environment $e$: the source writes $p^e$ for it, but the wiki reserves $p$ for the number of trainable parameters and the linter reports a reserved-symbol error on $p^e$, so the prose reads $q^e$ and the quote keeps $p^e$.

## Remarks

- The task is constructed so that the colour is spurious by design: it is more strongly correlated with the label than the digit is, so any algorithm that minimizes training error exploits it, and the test environment reverses the correlation. The finding is that the invariance objective recovers the digit-based rule from data alone, without an oracle.
- The numbers are accuracies on synthetic MNIST-derived data, not on natural data; the source reports no experiment on natural images.
- The invariance the trained model achieves is approximate: the source notes that the IRM model does not achieve perfect invariance, particularly at the tails of the distribution of the model's one-dimensional logit — the source writes `P(h)` with `h = Phi(x)` — and suspects finite-sample effects.
- This is the source's evidence that the paradigm works in a nonlinear setting; [[A representation invariant across enough training environments is invariant across all environments]] is its theorem for the linear case, and the Colored MNIST experiment is not covered by it.