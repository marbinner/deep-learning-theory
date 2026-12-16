---
type: definition
kind: quantity
summary: A multi-class ramp loss on the confidence margin of each example, with a separate confidence margin threshold for every class.
source: "[[cortes2025balancing]]"
locator: "Definition 5.1"
review: draft
---

Let $h:\mathcal{X}\times\mathcal{Y}\to\mathbb{R}$ be a scorer on $c$ classes, let $\rho_h(x,y)=h(x,y)-\max_{y'\ne y}h(x,y')$ be its margin on $(x,y)$, and let $\rho=(\rho_1,\ldots,\rho_c)$ with $\rho_k>0$. With the ramp function $\Psi_\rho(u)=\min(1,\max(0,1-u/\rho))$, the **class-imbalanced $\rho$-margin loss** is

$$\mathcal{M}_\rho(h,x,y)=\sum_{k=1}^{c}\Psi_{\rho_k}\bigl(\rho_h(x,y)\bigr)\mathbf{1}\{y=k\}.$$

```quote
For a labeled example $(x,y)\in{\mathscr{X}}\times{\mathscr{Y}}$, the
margin $\rho_{h}(x,y)$ of a hypothesis $h\in{\mathscr{H}}$ is given by
$\rho_{h}(x,y)=h(x,y)-\max_{y^{\prime}\neq y}h(x,y^{\prime})$, which is the
difference between the score assigned to $(x,y)$ and that of the
next-highest scoring label.
[...]
#### Definition 5.1 (Multi-class class-imbalanced margin loss) .

For any ${\boldsymbol{\rho}}=[\rho_{k}]_{k\in[c]}$, the multi-class
class-imbalanced ${\boldsymbol{\rho}}$-margin loss is the function ${\mathsf{L}}_{{\boldsymbol{\rho}}}\colon{\mathscr{H}}_{\mathrm{all}}\times{\mathscr{X}}\times{\mathscr{Y}}\to\mathbb{R}$, defined by:

$${\mathsf{L}}_{{\boldsymbol{\rho}}}(h,x,y)=\sum_{k=1}^{c}\Phi_{\rho_{k}}\left(\rho_{h}(x,y)\right)1_{y=k}.$$
```

> [!notation]
> - $h$ — the scorer or hypothesis.
> - $c$ — the number of classes.
> - $\rho$ — the vector of class confidence margins.
> - $u$ — the argument of the ramp function.
> - $\Psi_\rho$ — the ramp function $u\mapsto\min(1,\max(0,1-u/\rho))$. The source writes it `$\Phi_{\rho}$`.
> - $\mathcal{M}_\rho$ — the class-imbalanced margin loss. The source writes it `${\mathsf{L}}_{{\boldsymbol{\rho}}}$`.

## Remarks

The source also defines a binary $(\rho_+,\rho_-)$-margin loss and proves consistency of both losses. The wiki writes the ramp function as $\Psi_\rho$ and the loss as $\mathcal{M}_\rho$ because the source's letters are used for other quantities in the wiki.
