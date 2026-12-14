---
type: result
summary: On MNIST with a fifth of the training labels randomised, the Bayesian posterior is less biased towards low-error functions and the agreement between SGD and the posterior weakens.
rigor: empirical
provenance: published
source: "[[mingard2021sgd]]"
locator: "Section 6, Figure 6"
assumes: ["[[MNIST]]", "[[Randomised training labels]]", "[[Cross-entropy loss]]", "[[Squared loss]]", "[[Training stops at zero training error]]", "[[Truncated Gaussian initialization]]", "[[Gaussian initialization of a fully connected network]]"]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[SGD as a Bayesian sampler]]"]
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

On [[MNIST]], with a fraction of the training labels [[Randomised training labels|randomised]], the [[Bayesian posterior over functions]] is less strongly biased towards functions of low generalisation error, and the agreement between the [[Optimiser probability|optimiser probability]] and the posterior weakens. In one experiment, with a fifth of the training labels randomised and the [[Squared loss|squared loss]], the functions that both the optimiser and the posterior find carry 99.3% of the posterior probability but only 24.3% of the optimiser probability, so most of the optimiser's probability is on functions that the posterior gives little probability to; the source reports that the correlation is much less pronounced than without randomisation.

```quote
As we can see in Figure 6(b), this results in a less strongly biased posterior. The mean log-probability $\langle\log(P_{\textrm{B}}(f|S))\rangle$ v.s. $\epsilon_{G}$ curve becomes less steep with increasing corruption [...] For the $20\%$ and $50\%$ corruption this is clearly not the case, and a huge number of functions with larger error will dominate $P_{\textrm{B}}(f|S)$ and $P_{\textrm{SGD}}(f|S)$. As can be seen in Figure 6(c), one effect of weaker bias is that the correlation between the optimiser and the Bayesian sampling is much less strong.
```

## Method

The posterior is computed with the expectation propagation approximation for the cross-entropy loss and by direct sampling for the squared loss, as in the source's other experiments. The optimiser probability in the experiment quoted here is estimated from runs of a two-hidden-layer fully connected network of width 1024, stopped at zero training error, on MNIST with 20% of the labels randomised; the test set has 50 inputs, and the functions found by the optimiser are compared with the posterior on the same inputs.

## Remarks

- The result is a limit on the agreement: the source's heuristic argument for the agreement needs the prior bias to be strong enough to overcome the number of functions at each error, and randomising the labels weakens that bias (Section 6). The source names the optimiser of the corrupted experiment Adam and reads the weaker bias seen in its Figure 6(b) as the cause of the weaker correlation in Figure 6(c).
- The measurement of the agreement with corruption is on one dataset, one architecture and one loss, at a corruption of 20%; the posterior's loss of bias is reported for the cross-entropy loss and several corruption levels.
- The source labels the optimiser probability of the corrupted experiment `$P_{\textrm{SGD}}(f|S)$` in the caption of its Figure 6 and as "the optimiser" in the text, while naming Adam as the optimiser; this note follows the text and says only "the optimiser".
