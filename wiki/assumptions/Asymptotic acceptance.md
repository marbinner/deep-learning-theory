---
type: assumption
summary: The weights are scaled by a factor that goes to infinity, and the network accepts a language when its output tends to the indicator of that language.
axis: regime
source: "[[merrill2019sequential]]"
locator: "Definition 2.2"
review: draft
---

The parameters of the network are multiplied by a scale that goes to infinity, and the network is said to accept a language when its output, as a function of the input, tends pointwise to the indicator of the language. This is the asymptotic notion of acceptance under which the automata characterizations of [[merrill2019sequential]] are stated.

```quote
Let $L$ be a language with indicator function $\mathbbm{1}_{L}$. A neural sequence acceptor $\hat{\mathbbm{1}}$ with weights $\theta$ asymptotically accepts $L$ if

$$\lim_{N\rightarrow\infty}\hat{\mathbbm{1}}^{N\theta}=\mathbbm{1}_{L}.$$

Note that the limit of $\hat{\mathbbm{1}}^{N\theta}$ represents the function that $\hat{\mathbbm{1}}^{N\theta}$ converges to pointwise.
```

## Remarks

The scale is written `N` in the source and is not a size of the model. The definition is what turns a continuous network into a discrete automaton in the limit; the source says the internal connections approach a discrete computation graph and the probabilistic output approaches an indicator function (Section 2).
