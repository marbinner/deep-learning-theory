---
type: result
summary: On a synthetic recurrence whose influence balances across lags, truncated backpropagation through time diverges at truncation lengths 10 and 100 and converges at 200, while the unbiased estimator converges reliably.
rigor: empirical
provenance: published
source: "[[tallec2017unbiasing]]"
locator: "Sections 2, 6.1 and Figure 3"
assumes: ["[[Truncated backpropagation through time]]", "[[Additive per-step objective]]"]
unreported: [data, target, initialization, regime]
about: ["[[Accuracy of truncated recurrent gradients]]"]
architectures: ["[[Recurrent networks]]"]
review: draft
---

On a synthetic recurrence whose influence on one step of the state balances across lags — a row of $p + n = 23$ agents in which the $p$ leftmost push the leftmost agent's state up at every step, the $n$ rightmost push it down, and the push of agent $k$ reaches the leftmost agent only after $k$ steps, so that after $23$ steps the signal has had time to travel through the network — training with [[Truncated backpropagation through time|truncated backpropagation through time]] diverges at the truncation lengths $K = 10$ and $K = 100$, and at $K = 200$, above the $23$ steps the influence needs, finally converges, at a faster rate than the unbiased estimator. The paper says the bias makes truncated backpropagation through time "ill-balance temporal dependencies and estimate the overall gradient with a wrong sign", and reducing the learning rate does not prevent the divergence; the unbiased estimator converges reliably on every one of the five random runs the paper plots. On character-level Penn Treebank, at a truncation length of $50$, truncated backpropagation through time reaches 1.43 bits per character on the test set against 1.40 for the unbiased estimator: a slight gain for the unbiased estimator rather than a divergence, though truncated backpropagation through time is better on the training error.

```quote
Truncated BPTT diverges even for truncation ranges largely above the intrinsic temporal scale of the system. This is an expected result: due to bias, truncated BPTT ill-balances temporal dependencies and estimates the overall gradient with a wrong sign. [...] reducing the learning rate will not prevent divergence. On the other hand, ARTBP reliably converges on every run.
```

## Method

The experiment of Section 6.1 of the source is an online training run. The recurrence is the linear dynamical system of its Eq. (15): a state $s_t$ of $p + n = 23$ agents, updated by $s_{t+1} = A s_t + (\theta, \ldots, \theta, -\theta, \ldots, -\theta)^\top$ with $A$ the bidiagonal matrix with $A_{k,k} = A_{k,k+1} = 1/2$ and $0$ elsewhere, and the loss is the squared distance of the first agent's state to one, Eq. (16). One parameter $\theta$ is trained. The truncated estimator runs on subsequences of length $K$; the unbiased estimator (ARTBP) uses mean truncation length $L_0 = 16$ and $\alpha = 6$; five random runs of the unbiased estimator are plotted, and one deterministic run of each truncation length. Learning rates decrease as $\eta_0 / \sqrt{1 + t}$ with $\eta_0 = 3 \times 10^{-4}$. The loss is averaged over timesteps $1$ to $t$ and plotted against $t$ on a log scale.

> [!notation]
> - $s_t$ — the state of the row of agents at step $t$; the source writes it `s_{t}`.
> - $\alpha$ — the tail parameter of the ARTBP truncation distribution, which the source sets to $6$; the source writes it `\alpha`.

## Remarks

- The finding is an experiment, not a theorem: the paper says the wrong sign of the gradient is an "expected result" of the bias but does not prove it for this task, and the divergence is reported on this one synthetic recurrence.
- The source does not say what the truncation length must be to succeed here; it reports that $K = 200$, above the $23$ steps the influence needs, finally converges, and does so at a faster rate than the unbiased estimator, because this particular problem is deterministic and so a deterministic gradient scheme converges geometrically like $O(\mathrm{e}^{-\lambda t})$ while the stochastic estimator, randomized over its truncations, cannot converge faster than $O(t^{-1/2})$. The paper does not measure at which length below $200$ training starts to converge.
- The direction of the bias — the estimate favors short-term dependencies — is what the definition of the algorithm says: the terms of the full gradient from losses more than $K$ steps after the parameter's step are dropped. What the experiment adds is that dropping them can invert the sign of the update and make training diverge.
- The Penn Treebank comparison is one LSTM with one run per method; the paper notes it could not reproduce the reported state of the art even with truncated backpropagation through time.