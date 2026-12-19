---
type: result
summary: "On the XOR hypercube with an extreme spurious correlation, online minibatch SGD on a two-layer ReLU network drives the majority-group accuracy to one and the minority-group accuracy to zero."
rigor: proved
kind: theorem
provenance: published
source: "[[labonte2026sgd]]"
locator: "Theorem 3.2"
assumes: ["[[A spurious correlation of strength lambda in an XOR task on the Boolean hypercube]]", "[[A scaling of the width, the learning rate and the batch size with the dimension]]"]
models: ["[[Two-layer network]]"]
shows: []
about: ["[[Feature discovery under competition]]"]
review: draft
---

Train a [[Two-layer ReLU network (definition)|two-layer ReLU network]] of width $\mathrm{p}$ by [[One-pass SGD|online minibatch SGD]] on the [[Logistic loss]], on the data of [[A spurious correlation of strength lambda in an XOR task on the Boolean hypercube]] under the scalings of [[A scaling of the width, the learning rate and the batch size with the dimension]]: learning rate $\eta$ between $\log(d)d^{-C}$ and $\log^{-3}(d)$, width $\mathrm{p}$ between $\log^{5}(d)$ and $d^{C}$, initialization scale $\mathrm{s}$ between $d^{-C/2}$ and $\log^{-5C}(d)$, batch size much larger than $d\log^{6}(d)\mathrm{s}^{-2}$, and spurious strength $\mathrm{q} \ll \log^{-1}(d)$ — the extreme-correlation regime, in which the minority group has vanishing probability. Then, with probability at least $1 - d^{-C}$, after $T \asymp \log(d)(\log\log(d))^{-1}\eta^{-1}$ iterations when the initialization scale is a polylogarithmic inverse power of $d$, or $T \asymp \log(d)\eta^{-1}$ iterations when it is an inverse polynomial power of $d$, the accuracy on the majority group is at least $1 - d^{-C}$ and the accuracy on the minority group at most $d^{-C}$: the trained network is the spurious predictor, and the XOR signal is not learned.

```quote
If Assumption 3.1 is satisfied, then with probability at least $1-d^{-C}$, upon [...] iterations of online minibatch SGD under the $\ell_{\rho}$ loss, we have [...]
```

The source adds after the theorem that it implies the majority-group accuracy tends to $1$ while the minority-group accuracy tends to $0$ as $d\to\infty$, and that it is proved at the end of Section E.2.

> [!notation]
> - $\mathrm{p}$ — the width of the two-layer ReLU network: the source's $p$; the wiki's $p$ is the number of trainable parameters, so this note writes the width upright.
> - $T$ — the number of SGD iterations of the statement.
> - $C$ — the large enough constant of the source's Assumption 3.1 and Theorem 3.2: the exponent of $d$ in the probabilities and in the scalings.

## Proof

The source proves it at the end of its Section E.2, by a characterization of the feature-learning dynamics in three phases (Ia, Ib and II): in Phase Ia the spurious feature's sign aligns with the second-layer weights; in Phase Ib the spurious feature grows exponentially fast while the signal feature grows slowly and is not yet suppressed, and the margins on the two groups concentrate; and in Phase II the spurious weight keeps growing monotonically, more slowly, while the signal feature is actively suppressed, which drives the majority-group accuracy up and the minority-group accuracy down.

## Remarks

- The theorem needs the extreme-correlation regime $\mathrm{q} \ll \log^{-1}(d)$: the source's Remark 3.4 says the condition is required only for its Phase II analysis, and its Phase I analysis holds with constant strength. The constant-strength case is outside the theorem and is what [[The XOR signal can be learned when the spurious correlation is constant, and the spurious feature is not forgotten]] addresses by simulation.
- The source's Remark 3.3 reads the sample complexity $m \cdot T$: with the polylogarithmic initialization scale the spurious feature dominates at the sample complexity for learning XOR up to $\log\log$ factors, and with the polynomial one the iteration count matches the prior work on XOR learning but needs a large polynomial batch size.
- The theorem fixes the architecture (the source's two-layer ReLU network), the objective (the logistic loss), the algorithm (online minibatch SGD), and the initialization scale: the source's $\theta$ scales both layers' weights — the first-layer weights uniform on the sphere of radius $\theta$, so the first-layer norm is $\theta$ and the second-layer weights at $\pm\theta$ (its Section 2.2) — and the two regimes of $\theta$ give the two iteration counts.
- On [[Feature discovery under competition]]: in the setting of this result — a [[Two-layer ReLU network (definition)|two-layer ReLU network]] trained by [[One-pass SGD|online minibatch SGD]] on the [[Logistic loss]] on the data of [[A spurious correlation of strength lambda in an XOR task on the Boolean hypercube]], where the XOR signal and the spurious correlation each predict the label — it answers the question in one setting: under the scalings of [[A scaling of the width, the learning rate and the batch size with the dimension]] with spurious strength $\mathrm{q} \ll \log^{-1}(d)$, the trained network is the spurious predictor and the XOR signal is not learned.