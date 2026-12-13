---
type: definition
kind: quantity
summary: The loss after keeping only the Fourier components at the key frequencies, or after removing them, used to track a network's progress from memorising to generalising.
source: "[[nanda2023progress]]"
locator: "Section 5.1"
about: ["[[Grokking]]"]
review: draft
---

Let a model have produced logits for every input pair $(a, s)$ of a [[Modular addition task]]. A two-dimensional discrete Fourier transform writes the logits as a sum of waves in $a$ and $s$. Fix a set $J$ of key frequencies, those at which the neuron-to-logit map of the trained model has non-negligible weight, and write $\omega_k = 2\pi k/P$ for the frequency of index $k$. The **restricted loss** is the loss of the network after every Fourier component is set to zero except the constant term and the 20 terms at the key frequencies $k \in J$ (the products of $\sin$ and $\cos$ of $\omega_k a$ and $\omega_k s$, the waves at the four frequency pairs $(\pm k, \pm k)$). The **excluded loss** is the loss after only those key components are set to zero.

```quote
We translate the ablations in Section 4.4 into two progress measures: restricted and excluded loss. [...] Restricted loss. Since the final network uses a sparse set of frequencies $w_{k}$, it makes sense to check how well intermediate versions of the model can do using only those frequencies. To measure this, we perform a 2D DFT on the logits to write them as a linear combination of waves in $a$ and $b$, and set all terms besides the constant term and the $20$ terms corresponding to $\cos(w_{k}(a+b))$ and $\sin(w_{k}(a+b))$ for the five key frequencies to $0$. We then measure the loss of the ablated network. [...] Excluded loss. Instead of keeping the important frequencies $w_{k}$, we next remove only those key frequencies from the logits but keep the rest.
```

> [!notation]
> - $J$ — the set of key frequencies of a trained model.
> - $\omega_k$ — the angular frequency of index $k$, $\omega_k = 2\pi k/P$.

## Remarks

The source writes `w_k` for the frequency. It measures the excluded loss on the training data, where it separates the part of the fit that comes from the generalizing algorithm from the part that comes from memorisation. The key frequencies are found by transforming the neuron-to-logit map; the mainline model has five of them.
