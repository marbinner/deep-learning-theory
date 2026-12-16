---
type: assumption
summary: The loss of one example is smooth in the parameters and in the input, with the same constants for every example and every parameter value.
axis: objective
source: "[[wang2022convergence]]"
locator: "Assumption 1"
review: draft
---

The loss $f(\theta, x)$ of one example, a function of the parameters $\theta$ and of the input $x$, has Lipschitz gradients in both arguments: there are positive constants — the source writes them $L_{\theta\theta}$, $L_{\theta x}$ and $L_{x\theta}$, with subscripts that say which arguments each one compares — such that for all $\theta, \theta'$ and all $x, x'$, the gradient of the loss in the parameters changes by at most the first constant times the change in the parameters, the gradient of the loss in the parameters changes by at most the second constant times the change in the input, and the gradient of the loss in the input changes by at most the third constant times the change in the parameters.

```quote
Assumption 1. The function $f({\bm{\theta}};\mathbf{x})$ satisfies the gradient Lipschitz conditions as follows

$\displaystyle\sup_{\mathbf{x}}\|\nabla_{{\bm{\theta}}}f({\bm{\theta}},\mathbf{x})-\nabla_{{\bm{\theta}}}f({\bm{\theta}}^{\prime},\mathbf{x})\|_{2}$
$\displaystyle\leq \Lambda_{\theta\theta}\|{\bm{\theta}}-{\bm{\theta}}^{\prime}\|_{2}$

$\displaystyle\sup_{{\bm{\theta}}}\|\nabla_{{\bm{\theta}}}f({\bm{\theta}},\mathbf{x})-\nabla_{{\bm{\theta}}}f({\bm{\theta}},\mathbf{x}^{\prime})\|_{2}$
$\displaystyle\leq \Lambda_{\theta x}\|\mathbf{x}-\mathbf{x}^{\prime}\|_{2}$

$\displaystyle\sup_{\mathbf{x}}\|\nabla_{\mathbf{x}}f({\bm{\theta}},\mathbf{x})-\nabla_{\mathbf{x}}f({\bm{\theta}}^{\prime},\mathbf{x})\|_{2}$
$\displaystyle\leq \Lambda_{x\theta}\|{\bm{\theta}}-{\bm{\theta}}^{\prime}\|_{2},$

where $\Lambda_{\theta\theta},\Lambda_{\theta x},\Lambda_{x\theta}$ are positive constants.
```

> [!notation]
> - $\mu_{\mathrm{conc}}$ — the strong concavity constant of the loss in the input that [[Local strong concavity of the loss in the input]] declares; that note writes it $\mu$, and this note gives it a subscript so that the two letters do not collide.

## Remarks

- The source writes all three constants for one loss of the parameters and the input with the letter L and subscripts; this note keeps the source's spelling inside the quote above and writes the constants out in words in its own text, because the wiki's registry reserves the bare letter L for the depth of a network. The first constant is the smoothness constant of [[Lipschitz gradient of the loss on every example]], written with a subscript that says which arguments it compares. The two input conditions are new: [[Adversarial training]] differentiates the loss in the input to build the adversary, so the bound on that gradient is part of what the convergence proof of [[wang2022convergence]] needs.
- The source notes that ReLU is non-differentiable, and justifies the condition for overparameterized networks with the result that the loss of such networks is semi-smooth (Section 4.2).
- The constants appear in the bound of [[Training against gradually stronger adversarial examples converges to a stationary point]] through the combination of the three constants over the strong concavity constant $\mu_{\mathrm{conc}}$ that [[Local strong concavity of the loss in the input]] declares: the product of the two constants that compare the parameter-gradient with the input, divided by $\mu_{\mathrm{conc}}$, plus the constant that compares the parameter-gradient with the parameters; a loss with a large input-gradient in the parameters therefore converges more slowly.