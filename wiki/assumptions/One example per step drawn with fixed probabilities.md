---
type: assumption
summary: SGD takes each step on one training example, drawn independently of all other steps with probabilities that stay the same.
axis: algorithm
source: "[[gess2026large]]"
locator: "Section 1.2"
review: draft
---

[[Stochastic gradient descent (definition)|Stochastic gradient descent]] runs at a fixed learning rate $\eta$ with the batch size $B=1$. The example of each step is drawn independently of all other steps, example $i$ with a probability $\nu_i>0$ that does not change during training.

```quote
We consider parameters $\Theta=\Theta(t)$ updated in discrete time steps $t=0,1,\dots$ according to (SGD) with minibatch size $b=1$, with $B(t+1)=\{i(t+1)\}$ sampled independently across timesteps according to the distribution $\{p_{i}\}$
```

> [!notation]
> - $\nu_i$ — the probability with which a step draws example $i$; the probabilities add up to one.

## Remarks

- With equal probabilities this is sampling with replacement. An epoch that visits every example once in a random order does not meet the condition, since its draws depend on each other.
- The source writes the probabilities as `p_i`.
- The quote is from version 1 of the source. Version 2 says the same in other words, in the paragraph after its equation (SGD) in Section 1.2.
