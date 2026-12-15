---
type: definition
kind: procedure
summary: The update rule that trains the discriminator with a fast learning rate and the generator with a slow one, by stochastic approximation with two time scales.
axis: algorithm
source: "[[heusel2017gans]]"
locator: "Eq. (1)"
review: draft
---

A **two time-scale update rule** (TTUR) trains the two players of a [[Generative adversarial network (definition)|generative adversarial network]] with different learning rates. The discriminator has parameter vector $u$ and a loss, the generator has parameter vector $v$ and a loss, and each is updated by a stochastic gradient of its loss on a minibatch:

$$u_{n+1} = u_n + c_n \bigl( g(v_n, u_n) + M_n \bigr), \qquad v_{n+1} = v_n + a_n \bigl( h(v_n, u_n) + M_n \bigr),$$

where $g$ and $h$ are the true gradients of the two losses with respect to the two parameter vectors, $M_n$ is the minibatch error of the two updates, and $c_n$ and $a_n$ are the learning rates of the discriminator and of the generator. The loss functions may be the original GAN losses or losses not related to each other, such as the Wasserstein GAN's; the rule is a two time-scale stochastic approximation in which the discriminator is the fast player and the generator the slow one.

```quote
For a two time-scale update rule (TTUR),
we use the learning rates $b(n)$ and $a(n)$ for the discriminator and
the generator update, respectively:

$\displaystyle\bm{w}_{n+1}$
$\displaystyle=\bm{w}_{n}+\ b(n)\left(\bm{g}\big(\bm{\theta}_{n},\bm{w}_{n}\big)+\bm{M}^{(w)}_{n}\right),\ \bm{\theta}_{n+1}=\bm{\theta}_{n}+a(n)\ \left(\bm{h}\big(\bm{\theta}_{n},\bm{w}_{n}\big)+\bm{M}^{(\theta)}_{n}\right).$

(1)
```

> [!notation]
> - $u$ — the parameter vector of the discriminator, as one vector.
> - $v$ — the parameter vector of the generator, as one vector.
> - $g$ — the update field of the discriminator: the gradient of its loss with respect to $u$.
> - $h$ — the update field of the generator: the gradient of its loss with respect to $v$.
> - $M_n$ — the minibatch error of the stochastic gradient of the two updates at step $n$.
> - $c_n$ — the discriminator's learning rate at step $n$.
> - $a_n$ — the generator's learning rate at step $n$.

## Remarks

- The source writes the learning rates as $c(n)$ and $a(n)$, functions of the step; this note writes them as sequences $c_n$ and $a_n$, as the wiki writes the step-dependent quantities. The source writes the parameter vectors as `\bm{w}` and `\bm{\theta}` and the update fields as `\bm{g}` and `\bm{h}`; the wiki writes them $u$ and $v$, because `$w$` and `$\theta$` are reserved symbols of the wiki, and drops the bold, which adds nothing that the declaration does not say.
- The source's setting is not restricted to min-max GANs but is valid for all other, more general GANs for which the discriminator's loss function is not necessarily related to the generator's, and it names the original GAN losses, their improved versions and the Wasserstein GAN as examples.
- The rule names the two learning rates, not their relation; the relation the convergence theorem needs, $a_n = o(c_n)$ with both sequences decaying to zero, is [[The generator learning rate eventually falls below the discriminator's]].
- [[Generative adversarial game (definition)|The game]] the rule trains is the minimax game of the [[Generative adversarial network (definition)]]; the rule says how the two players move, and the game says what they play over.
