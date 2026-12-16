---
type: definition
kind: procedure
summary: The heavy ball recursion evaluated with the gradient of a minibatch loss, with a constant step size and momentum parameter.
axis: algorithm
source: "[[papazov2024leveraging]]"
locator: "Section 4, Eq. (9)"
uses: ["[[Heavy ball momentum]]"]
about: ["[[Momentum]]"]
review: draft
---

**Stochastic momentum gradient descent** (SMGD) with step size $\eta > 0$, momentum parameter $\beta \in [0,1)$, and minibatches $\mathcal{M}_k$ iterates

$$\theta_{k+1} = \theta_k - \eta \nabla_\theta \mathcal{L}_{\mathcal{M}_k}(\theta_k) + \beta (\theta_k - \theta_{k-1}), \qquad k \ge 0,$$

with $\theta_1 = \theta_0$, where $\mathcal{L}_{\mathcal{M}_k}$ is the training objective averaged over the batch $\mathcal{M}_k$. At $\beta = 0$ this is stochastic gradient descent.

```quote
For step size ${\gamma}>0$ and momentum parameter ${\beta}\in[0,1)$, the SMGD recursion writes as follows:

$\displaystyle\begin{split}&u_{k+1}=u_{k}-{\gamma}\nabla{\mathcal{L}}_{\mathcal{B}_{k}}({\theta}_{k})\odot v_{k}+{\beta}(u_{k}-u_{k-1})\\
&v_{k+1}=v_{k}-{\gamma}\nabla{\mathcal{L}}_{\mathcal{B}_{k}}({\theta}_{k})\odot u_{k}+{\beta}(v_{k}-v_{k-1}),\end{split}$

(9)

where
$L_{\mathcal{B}_{k}}({\theta})\coloneqq\frac{1}{2B}\sum_{i\in\mathcal{B}_{k}}(y_{i}-\langle u\odot v,x_{i}\rangle)^{2}$ corresponds to the partial loss over the batch $\mathcal{B}_{k}\subset[n]$ of size $B$.
```

> [!notation]
> - $\beta$ — the momentum parameter, a number in $[0,1]$.
> - $\mathcal{M}_k$ — the minibatch drawn at step $k$, of size $B$; the source writes it $\mathcal{B}_k$.

## Remarks

- The update above is the general form; [[papazov2024leveraging]] writes it for the two factors of a diagonal linear network, with predictor coefficient vector the entrywise product of the factors and the first two iterates equal. Here $\eta$ is the paper's step size `\gamma`, and the momentum parameter is the paper's `\beta`.
- At full batch ($B = n$) and deterministic gradients this is the [[Heavy ball momentum|heavy ball]] update, with the wiki's step size $\eta$ and momentum parameter $\beta$.
