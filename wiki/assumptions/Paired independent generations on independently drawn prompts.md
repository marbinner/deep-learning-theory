---
type: assumption
summary: "Prompts are drawn independently from a population, and independent base and post-RL generations are paired on each prompt."
axis: data
source: "[[yang2026when]]"
locator: "Section 2"
review: draft
---

Prompts $i=1,\dots,M$ are drawn independently from a population, with latent base success probability $u_i\in[0,1]$ and post-RL success probability $v_i\in[0,1]$. On each prompt, $\gamma_i$ correct out of $N_i$ independent base generations and $\delta_i$ correct out of $N_i'$ independent post-RL generations are observed, paired on the same prompt; given the latent probabilities, $\gamma_i$ is binomial with $N_i$ trials and success probability $u_i$, and $\delta_i$ is binomial with $N_i'$ trials and success probability $v_i$.

```quote
Consider a population of prompts from which $m$ prompts $i=1,\dots,m$ are drawn i.i.d. with latent base success probability $p_{i}\sim F$ on $[0,1]$ and post-RL success probability $q_{i}\in[0,1]$. On each prompt $i$, we observe $c_{i}\sim\mathrm{Bin}(n_{i},p_{i})$ successes out of $n_{i}$ i.i.d. base generations and $d_{i}\sim\mathrm{Bin}(n_{i}^{\prime},q_{i})$ successes out of $n_{i}^{\prime}$ i.i.d. post-RL generations, paired on the same prompt.
```

> [!notation]
> - $M$ — the number of prompts drawn from the population.
> - $u_i$ — the base model's success probability on prompt $i$.
> - $v_i$ — the post-RL model's success probability on prompt $i$.
> - $N$ — the number of independent generations per prompt; prompt $i$ has $N_i$ base generations and $N_i'$ post-RL generations.
> - $\gamma_i$ — the number of correct base generations for prompt $i$.
> - $\delta_i$ — the number of correct post-RL generations for prompt $i$.

## Remarks

- The source writes the number of prompts as `m`, the latent probabilities as `p_i` and `q_i`, the numbers of generations as `n_i` and `n_i'`, and the correct counts as `c_i` and `d_i`; this note writes $M$, $u_i$, $v_i$, $N_i$, $N_i'$, $\gamma_i$ and $\delta_i$ because $m$ is the wiki's width, $n$ is the training sample size, $p$ is the parameter count and the letter q is used for a reference distribution in this wiki's reach.
- The counts are paired on the same prompt, which is what allows a prompt-level comparison of the two models (Section 2).
