---
type: definition
kind: quantity
summary: The loss after keeping only the Fourier components at the key frequencies, or after removing them, used to track a network's progress from memorising to generalising.
source: "[[nanda2023progress]]"
locator: "Section 5.1"
about: ["[[Grokking]]"]
review: draft
---

Let a model have produced logits for every input pair $(a, s)$ of a [[Modular addition task]]. A two-dimensional discrete Fourier transform writes the logits as a sum of waves in $a$ and $s$. Fix a set $J$ of key frequencies, those at which the neuron-to-logit map of the trained model has non-negligible weight, and write $\omega_k = 2\pi k/P$ for the frequency of index $k$. The **restricted loss** is the loss of the network after every Fourier component is set to zero except the constant and the components $\cos(\omega_k(a+s))$ and $\sin(\omega_k(a+s))$ for $k \in J$. The **excluded loss** is the loss after only those key components are set to zero.

> [!notation]
> - $J$ — the set of key frequencies of a trained model.
> - $\omega_k$ — the angular frequency of index $k$, $\omega_k = 2\pi k/P$.

## Remarks

The source writes `w_k` for the frequency. It measures the excluded loss on the training data, where it separates the part of the fit that comes from the generalizing algorithm from the part that comes from memorisation. The key frequencies are found by transforming the neuron-to-logit map; the mainline model has five of them.
