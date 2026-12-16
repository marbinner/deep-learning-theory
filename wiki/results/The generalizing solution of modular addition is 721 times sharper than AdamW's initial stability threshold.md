---
type: result
summary: For a two-hidden-layer ReLU MLP on modular addition with full-batch AdamW and weight decay 0.1, the generalizing solution has Hessian sharpness 721 times the initial stability threshold set by epsilon.
rigor: empirical
provenance: published
source: "[[acharya2026grokking]]"
locator: "Section 5.4 and Figure 7; hyperparameters in Section 4"
assumes: ["[[Modular arithmetic task (definition)]]", "[[AdamW]]", "[[Weight decay (definition)]]", "[[Full-batch training]]"]
models: ["[[Modular arithmetic tasks]]"]
architectures: ["[[Multilayer perceptron]]"]
unreported: [objective, initialization, regime]
quantity: ["[[Sharpness (definition)]]"]
about: ["[[Grokking]]", "[[Slingshot mechanism]]"]
review: draft
---

For a two-hidden-layer ReLU multilayer perceptron of width 128 trained on modular addition at $P=41$ with full-batch AdamW at learning rate $10^{-4}$, weight decay $0.1$ and $\beta_1=0.9$, $\beta_2=0.999$, the source measures the [[Sharpness (definition)|Hessian sharpness]] of the generalizing solution against the initial stability threshold set by the denominator constant $\xi$. It reports a sharpness violation ratio of 721.31: the generalizing basin is about 721 times sharper than the initial threshold. The source interprets the delayed phase as the time for gradient variance to raise the adaptive stability ceiling $2(\sqrt{\nu_t}+\xi)/\eta$ above the basin's curvature and permit entry into it.

```quote
We provide direct evidence that a Spectral Stability Condition governs the delayed generalization. According to Edge of Stability (EoS) theory [6], the optimizer cannot stably enter a basin where curvature $\lambda_{max}^{H}$ exceeds the stability threshold $2/\eta_{eff}$.
[...]
Figure 7 illustrates the core mechanism. For the grokking task ($P=41$), the generalizing minimum is extremely sharp. The "Sharpness Violation Ratio" reaches 721.31x. This creates a Spectral Gate: the model is initially locked out of the generalizing basin. It remains trapped in the flat memorization basin until the accumulated gradient noise variance $\sqrt{v_{t}}$ increases the denominator of the effective step size. This variance accumulation raises the effective stability ceiling $2/\eta_{eff}$, eventually permitting entry into the sharp "Clock Circuit" basin.
```

## Method

The source trains a multilayer perceptron with two hidden layers of width 128 and ReLU activations on modular addition modulo $P$ with embeddings learned from scratch, using full-batch AdamW with learning rate $10^{-4}$, weight decay $0.1$ and $\beta_1=0.9$, $\beta_2=0.999$ (Section 4). In Figure 7 it compares Hessian sharpness with the initial stability limit determined by the denominator constant and with the ceiling raised by the accumulated second moment; at $P=41$ it reports a sharpness violation ratio of 721.31 (Section 5.4). The source does not state the loss function, initialization or an asymptotic size regime.

## Remarks

- The source derives its spectral gating inequality $\lambda_{\max}(H) < 2(\sqrt{\nu_t}+\xi)/\eta$ in Section 3.3 by matching moments of an adiabatic stochastic differential equation and applying the edge-of-stability condition. This is a heuristic derivation for AdamW, not a theorem for networks, and the measured sharpness ratio is an empirical finding.
- The experiments use weight decay $0.1$, whereas the slingshot observations and the conjecture [[The adaptive denominator makes the last-layer norm growth stall at high curvature]] are stated with no explicit regularization, and the source does not report its loss function.
- The measurement is of the Hessian sharpness of the generalizing solution, not of the last-layer weight norm cycles or of the curvature along the optimizer's update at a plateau. In Section 6.2 the source describes a slingshot as a variance-injection event that increases the second moment and lowers the effective step size, allowing entry into the sharper generalizing basin, and says that increasing the denominator constant halts slingshots because variance never dominates the denominator.
- The source writes the denominator constant as `\epsilon` and the second moment as `v_t`; this note writes them $\xi$ and $\nu_t$. It writes the Hessian sharpness as `\lambda_{max}^{H}`, which is $\lambda_{\max}(H)$ here.
- The paper reports a sharp generalizing basin and says gradient variance must lift the stability ceiling for the optimizer to enter it.
