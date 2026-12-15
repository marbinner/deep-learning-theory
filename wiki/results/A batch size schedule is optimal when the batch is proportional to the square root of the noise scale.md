---
type: result
summary: A schedule of batch sizes is optimal in the model of the exchange rate when the batch is proportional to the square root of the noise scale.
rigor: heuristic
provenance: published
source: "[[mccandlish2018empirical]]"
locator: "Appendix D.1, Equations D.1 to D.5"
about: "[[Critical batch size]]"
models: []
architectures: []
assumes: ["[[Stochastic gradient descent (definition)]]", "[[Batch gradient is a centered Gaussian]]"]
independent-of: [data, target, architecture, initialization, objective, regime]
review: draft
---

Write the noise scale along a training run as $\mathcal{B}_{\mathrm{noise}}(s)$, a function of $s$, the number of full-batch optimizer steps that the run has made. In the local model of the source, a step at batch size $B$ takes $1 + \mathcal{B}_{\mathrm{noise}}/B$ times as many steps as a full-batch step and reads $B$ times as many examples, so a schedule $B(s)$ costs $\mathrm{Steps}$ optimizer steps and reads $\mathrm{Examples}$ training examples to reach the level of performance the run aims at, where

$$\mathrm{Steps} = \int \left( 1 + \frac{\mathcal{B}_{\mathrm{noise}}(s)}{B(s)} \right) \mathrm{d}s, \qquad \mathrm{Examples} = \int \bigl( \mathcal{B}_{\mathrm{noise}}(s) + B(s) \bigr) \, \mathrm{d}s.$$

The exchange rate between examples and steps at batch size $B$ is

$$r = -\frac{\partial \mathrm{Examples}/\partial B}{\partial \mathrm{Steps}/\partial B} = \frac{B^2}{\mathcal{B}_{\mathrm{noise}}},$$

the two derivatives taken over one part of the run at batch size $B$. The source takes the schedule to be optimal when no transfer of examples from one part of the run to another saves a step, that is when $r$ is constant along the run, and its batch size is then

$$B(s) = \sqrt{ r \, \mathcal{B}_{\mathrm{noise}}(s) },$$

with $r$ a free constant that sets where on the tradeoff between training time and total compute the run sits. Substituting this into the two costs gives the tradeoff of the adaptive run,

$$\frac{\mathrm{Steps}}{\mathrm{Steps}_{\mathrm{least}}} - 1 = \gamma_{\mathrm{run}} \left( \frac{\mathrm{Examples}}{\mathrm{Examples}_{\mathrm{least}}} - 1 \right)^{-1}, \qquad \gamma_{\mathrm{run}} = \frac{\left( \int \sqrt{\mathcal{B}_{\mathrm{noise}}} \, \mathrm{d}s \right)^2}{\mathrm{Steps}_{\mathrm{least}} \mathrm{Examples}_{\mathrm{least}}},$$

where $\mathrm{Steps}_{\mathrm{least}} = \int \mathrm{d}s$ and $\mathrm{Examples}_{\mathrm{least}} = \int \mathcal{B}_{\mathrm{noise}} \, \mathrm{d}s$ are the least steps and the least examples any run could take, as $B \gg \mathcal{B}_{\mathrm{noise}}$ and $B \ll \mathcal{B}_{\mathrm{noise}}$ respectively. The factor $\gamma_{\mathrm{run}}$ measures how much the noise scale varies over the run: it equals $\mathbb{E}[\sqrt{\mathcal{B}_{\mathrm{noise}}}]^2 / \mathbb{E}[\mathcal{B}_{\mathrm{noise}}]$ over the run with every full-batch step weighted equally, it is $1$ when the noise scale is constant, and the source says that more variation in the noise scale pushes the factor closer to $0$, "yielding a corresponding predicted improvement in the Pareto front" (footnote 16). The range $\gamma_{\mathrm{run}} \in (0, 1]$ is this note's reading of that formula, a consequence of the inequality of the arithmetic and the geometric means and not a claim the source states.

```quote
The question is how to optimally distribute the training examples over the full training trajectory. [...] This “exchange rate” between examples and steps is $r=-\frac{\frac{d}{dB}\delta E}{\frac{d}{dB}\delta S}=\frac{B^{2}(s)}{\mathcal{B}(s)}$. If the distribution of training examples (and hence the batch size schedule) is optimal, then transferring examples from one part of training to another should not save any optimization steps. This means that the exchange rate $r$ should be constant throughout training. Thus the batch size should be varied in proportion with the square root of the noise scale: $B(s)=\sqrt{r\mathcal{B}(s)}$.
```

> [!notation]
> - $s$ — the number of full-batch optimizer steps that the run has made; the clock of the schedule.
> - $r$ — the exchange rate between training examples and optimizer steps, and the free constant of the optimal schedule.
> - $\mathrm{Steps}$ and $\mathrm{Examples}$ — the number of optimizer steps and of training examples that a schedule with batch size $B(s)$ takes over the whole run; the source writes them `$S$` and `$E$`, letters the wiki has already given.
> - $\mathrm{Steps}_{\mathrm{least}}$ and $\mathrm{Examples}_{\mathrm{least}}$ — the fewest optimizer steps and the fewest training examples that any run could take to reach the level of performance; the source writes them `$S_{\min}$` and `$E_{\min}$`.
> - $\gamma_{\mathrm{run}}$ — the factor by which the adaptive run's tradeoff is shifted; it measures the variation of the noise scale over the run, and the source writes it `$\gamma$`. The wiki's own $\gamma$ is the noise scale of an SGD trajectory ([[Noise scale of the SGD trajectory]]), which does not appear here.

## Remarks

- The exchange rate is derived for one step at a point of the loss landscape, where the batch gradient is an average of $B$ per-example gradients whose covariance falls as $1/B$ (Equation 2.2 of the source, which gives the mean and the covariance of the batch gradient and no more). Whether that error is Gaussian is not something the source says: [[Batch gradient is a centered Gaussian]] is the wiki's name for the standing hypothesis that it is, and the note lists it under `assumes` as a condition this wiki puts on the result, not as one the source states. The statement says nothing about which of the eight tasks of the source it was measured on: the calculation is about the cost of a step, and the source applies it over a whole run of any of them.
- The two costs the schedule is built from are the two limits of the source's own account of a step: a single full-batch step over which the loss rises by a fixed amount, which a batch of size $B$ reproduces in $1 + \mathcal{B}/B$ times as many steps and $B$ times as many examples (Appendix D.1, and Section 2.2 for the same statement as the small-batch and large-batch regimes). The source describes each limit: when the batch is much smaller than the noise scale, "increasing the batch size $B$ linearly increases the progress in loss", and when it is much larger, "increasing $B$ has almost no effect on the progress in loss", with "the switch between the two" at a batch of the order of the noise scale (Section 2.2); it does not write the cost of a batch of the same order as the noise scale. The statement joins the two limits into one schedule and so gives no claim about that in-between case.
- The statement is a calculation on the local model of the source, not a theorem about training: the exchange rate is derived for a single step of a loss expanded to second order in Section 2.2 (Equation 2.4), under the six assumptions and caveats that Section 2.4 of the same paper lists — short-horizon bias, poor conditioning, the simplified noise scale, learning-rate tuning, the quadratic approximation and generalization — and Appendix D applies it over a whole run by integrating along the trajectory. Two of the six bear on the batch size and so are conditions on the schedule itself: the cost of a step in Equation 2.5 is written with the variance ${\rm tr}(H\Sigma)/B$ of the batch gradient and the expected loss expanded to second order, so a run whose gradient noise is not small next to the true gradient, or whose third-order terms matter, is outside what the schedule is derived for. The source says of the local picture itself that it tells how to best improve the loss on the next gradient step, and that greedily choosing the best local improvement is generally not the best way to train (Section 2.4, caveat 1).
- The source writes the schedule `$B$` and the noise scale `$\mathcal{B}$`; the wiki writes the batch size $B$ ([[Notation for training]]) and the noise scale $\mathcal{B}_{\mathrm{noise}}$ ([[Gradient noise scale]]). Its `$S$`, `$E$`, `$S_{\min}$` and `$E_{\min}$` are letters the wiki has already given another meaning, so this note spells the two counts out; [[Critical batch size (definition)]] keeps the source's own spelling of the minima, where they are quoted rather than reused.
- What the statement says about a schedule that changes is that $B(s)$ tracks $\sqrt{\mathcal{B}_{\mathrm{noise}}(s)}$ at every point of the run. Whether the optimal schedule changes abruptly, smoothly or not at all is a property of the run's own noise scale, which the statement does not describe: the source states no theorem that the optimal schedule is the only one, and it does not say what the optimal schedule does at a point where the noise scale jumps.
- The constant $r$ is a free parameter of the source's own account, chosen between training time and total compute, with the choice $r = \mathrm{Examples}_{\mathrm{least}}/\mathrm{Steps}_{\mathrm{least}}$ putting both within a factor $1 + \sqrt{\gamma_{\mathrm{run}}}$ of optimal (footnote 15 of the source).
- The source names two other benefits of an adaptive batch size that this calculation does not cover: a constant proportion of gradient noise during training, and replacing adaptive learning rates (Appendix D.2).