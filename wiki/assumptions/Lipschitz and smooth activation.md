---
type: assumption
summary: The activation function is Lipschitz with a bounded gradient and its gradient is Lipschitz.
axis: architecture
source: "[[verma2019stability]]"
locator: "Section 3.3"
review: draft
---

The activation function $\varphi$ is Lipschitz and smooth: there are constants $\alpha_\varphi>0$ and $\nu_\varphi>0$ such that for all $a,a'$,

$$\lvert \varphi(a)-\varphi(a')\rvert\le \alpha_\varphi \lvert a-a'\rvert,\qquad \lvert \nabla \varphi(a)-\nabla \varphi(a')\rvert\le \nu_\varphi \lvert a-a'\rvert.$$

```quote
$\sigma-$Lipschitz Continuous and Smooth Activation Function: Our bounds hold for all activation functions which are Lipschitz-continuous and smooth. An activation function $\sigma(x)$ is Lipschitz-continuous if $|\nabla\sigma(x)|\leq\alpha_{\sigma}$, or equivalently, $|\sigma(x)-\sigma(y)|\leq\alpha_{\sigma}|x-y|$.
We further require $\sigma(x)$ to be smooth, namely, $|\nabla\sigma(x)-\nabla\sigma(y)|\leq\nu_{\sigma}|x-y|$. This assumption is more strict but necessary for establishing the strong notion of uniform stability. Some common activation functions satisfying the above conditions are ELU (with $\alpha=1$), Sigmoid, and Tanh.
```

> [!notation]
> - $\alpha_\varphi$ — the Lipschitz constant of the activation function; the source writes the activation as $\sigma$ and this constant as `$\alpha_{\sigma}$`.
> - $\nu_\varphi$ — the smoothness constant of the gradient of the activation function; the source writes it `$\nu_{\sigma}$`.
> - $a$ — a scalar argument of the activation function; $a'$ is a second one.

## Remarks

The source writes the activation as `$\sigma$`, which this wiki reserves for a standard deviation; here it is the wiki's activation $\varphi$. The source gives ELU, sigmoid and tanh as examples satisfying the condition.
