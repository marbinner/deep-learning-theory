---
type: assumption
summary: The source assumes linear algorithmic alignment between the network and the target, as stated by Xu et al. (2021).
axis: [architecture, target]
source: "[[ko2021learning]]"
locator: "Appendix A.2"
review: draft
---

The source assumes linear algorithmic alignment: replacing the multilayer perceptron modules of a network with linear functions must suffice for the network to simulate the target function, in which case the network can learn the target and extrapolate. The source attributes this assumption to [[xu2021how]], where it is Hypothesis 1.

```quote
Following Xu et al. (2021), we assume linear algorithmic alignment; if a neural network can simulate a target function $f$ by replacing MLP modules with linear functions, (i.e., the nonlinearities of the neural network is well matches with the target function, so the neural network only has to learn the linear (MLP) part), than it can correctly learn the target function, and thus can extrapolate well. With this hypothesis, we proceed as follows.
```

## Remarks

- The source states this assumption before its proof of Theorem 1 and proceeds under it in Appendix A.2; it is the hypothesis of [[Encoding nonlinearity in the architecture or representation lets a neural network extrapolate]].
- This condition and the fixed exponent setting of [[The generalized norm-based pooling exponents are set to infinity, one, infinity and zero]] are not stated in Theorem 1's formal statement, but the proof proceeds under both.
