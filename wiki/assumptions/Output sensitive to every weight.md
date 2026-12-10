---
type: assumption
summary: The output of the network stays sensitive to all of its weights during training, so that the effective number of degrees of freedom equals the number of parameters.
axis: architecture
source: "[[geiger2019jamming]]"
locator: "Section III"
review: draft
---

During training the network output stays sensitive to all of its weights, so that every parameter affects the output function and the effective number of degrees of freedom equals the number of parameters. The source checks this empirically for rectangular fully connected networks with a proper initialization, where the difference is small, equal to the number of hidden neurons, and comes only from the symmetry associated with each ReLU neuron.

```quote
In what follows we consider stability with respect to the $N_{\mathrm{eff}}$ directions orthogonal to those, which thus affect the output function. [...] we find empirically that for a proper initialization of the weights and rectangular fully connected networks, $N_{\mathrm{eff}}\approx N$ (the difference is small and equal to the number of hidden neurons, and only results from the symmetry associated with each ReLU neuron). Henceforth to simplify notations we will use the symbol $N$ to represent the number of effective parameters.
```

> [!notation]
> - $N$ — the number of parameters of the network, or of its effective degrees of freedom when the two differ.

## Remarks

The assumption rules out initializations that stop propagating the signal: there the output depends on one direction only, however many parameters the network has, and the source's argument does not apply. The source says usual training tricks, batch normalization, residual links and proper weight initialization, are expected to preserve the sensitivity, and calls for a test in a broader setting.
