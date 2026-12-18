---
type: result
summary: "Simulations of the XOR task with a constant spurious correlation find that the XOR signal can be learned, the spurious feature is not forgotten, and the network decomposes into disjoint subnetworks."
rigor: empirical
provenance: published
source: "[[labonte2026sgd]]"
locator: "Section 5.1"
assumes: ["[[A spurious correlation of strength lambda in an XOR task on the Boolean hypercube]]"]
models: ["[[Two-layer network]]"]
shows: []
unreported: []
about: ["[[Feature discovery under competition]]"]
review: draft
---

Simulate the training of the two-layer ReLU network of [[SGD drives the majority group of the XOR task to full accuracy and the minority group to none]] on the data of [[A spurious correlation of strength lambda in an XOR task on the Boolean hypercube]] with the spurious strength $\mathrm{q}$ a constant instead of vanishing with the dimension. The source's simulations find three things the extreme-correlation theorem does not cover: the XOR signal can be learned for large enough $\mathrm{q}$, because the spurious weight grows and then decreases and the weakening suppression lets several neurons pick up the signal direction; the spurious feature is not fully forgotten even for large $\mathrm{q}$; and the neurons decompose into disjoint subnetworks that emphasize only one of the two features. The source's idealized single-neuron analysis (its Section 5.2) gives a crossing time for the signal to overtake the spurious feature in one representative neuron, and states that a full formal analysis of the network dynamics is left open.

```quote
We find that the XOR signal can be learned for large enough $\lambda$, as the non-monotonic evolution of $\bm{w}_{\textnormal{sp}}$ reduces signal suppression, enabling several neurons to pick up $\bm{w}_{\textnormal{sig}}$ around step $500$. [...] An important observation about Figure 2(c) and Figure 2(d) is that the neurons decompose into disjoint subnetworks which emphasize only one of the signal or spurious feature [...] Moreover, the spurious feature is not fully “forgotten” even for large $\lambda$.
```

> [!notation]
> - $\psi$ — the logistic sigmoid function, which the source applies to the average margin in the Phase II recurrence for the spurious weight (its Section 4.2).
> - $\bar{\gamma}$ — the average margin: the mean of the margins of the majority and the minority groups (its Section 4.2), where a margin is the label times the prediction.

## Method

The source trains the two-layer ReLU network by online minibatch SGD on the logistic loss on the XOR hypercube with constant $\lambda$, and plots the norms of the signal and spurious weight components per neuron over training (its Figure 2, width $10$), together with the per-group margins (its Figure 3, width $50$). The margin plot (its Figure 3) uses dimension $100$, learning rate $0.05$, width $50$, initialization scale $0.01$ and batch size $5000$: for small $\lambda$ the margins concentrate about averages of $\pm$ the squared spurious weight, and for larger $\lambda$ the minority-group margin improves, eventually leading to perfect classification on both groups. The source's hypothesis, validated by its simulations, is that the Phase II recurrence for the spurious weight has a fixed point $\psi(\bar{\gamma}) = 1 - \mathrm{q}$ in the average margin: a constant $\mathrm{q}$ eventually overshoots it, the spurious weight begins to decrease geometrically, and the exponential suppression of the signal feature weakens.

## Remarks

- The finding is a simulation of the source's own model, not a theorem: the source states that a full formal analysis of the constant-strength case "will likely require new techniques", since the margin concentration of its Phase II analysis does not hold for large $\mathrm{q}$.
- The source gives the model and the training rule of its Section 2.2 — the two-layer ReLU network trained by online minibatch SGD on the logistic loss, with each neuron initialized i.i.d. uniform on the sphere of radius $\theta$ — and the sizes of its Figure 3; the statement names the regime the simulations run in, the spurious strength $\mathrm{q}$ a constant.
- The finding sits outside the hypotheses of [[SGD drives the majority group of the XOR task to full accuracy and the minority group to none]], which needs the extreme-correlation regime: the two are about different regimes of the same parameter. The source's Section 6 reads its constant-$\lambda$ results as corroborating two of Qiu et al.'s four findings — that the spurious feature is retained after the signal is learned, and that the two are learned by disjoint subnetworks; the learning of the XOR signal itself is the source's own simulation, which Section 6 does not list.
- On [[Feature discovery under competition]]: in the setting of this result — the same [[Two-layer ReLU network (definition)|two-layer ReLU network]] and [[A spurious correlation of strength lambda in an XOR task on the Boolean hypercube|XOR task]] as [[SGD drives the majority group of the XOR task to full accuracy and the minority group to none]], with the spurious strength $\mathrm{q}$ a constant — it measures the other direction of the question: for large enough $\mathrm{q}$ the spurious weight grows and then decreases, the weakening suppression lets several neurons pick up the XOR signal direction, and the signal is learned while the spurious feature is not forgotten.