---
type: result
summary: Rescaling the weights of an MLP once after memorisation, or starting it at a smaller norm, hardly moves the grokking time, because the norm returns; holding the norm does move it.
rigor: empirical
provenance: published
source: "[[khanh2026weightnorm]]"
locator: "Section 5, paragraphs on regularization and on a sustained hold; Figure 4"
assumes: ["[[Modular addition task]]", "[[AdamW]]", "[[Weight decay (definition)]]", "[[Full-batch training]]", "[[LeCun initialization]]"]
models: ["[[Modular arithmetic tasks]]"]
architectures: ["[[Multilayer perceptron]]"]
unreported: [objective]
shows: ["[[Grokking]]"]
about: ["[[Grokking]]"]
contradicts: ["[[Grokking comes from a weight norm that starts too high and has to fall to a critical value]]"]
review: draft
---

A two-layer MLP over token embeddings learns the [[Modular addition task|modular addition task]] with full-batch [[AdamW]] and [[Weight decay (definition)|weight decay]]. The critical norm is the weight norm at which the free run generalizes. Between memorisation and grokking, the weights are rescaled once to between $0.70$ and $1.30$ times the critical norm and then released. The median grokking time changes by a factor of $1.2$ over this range and stays within about 15% of the free run. Holding the norm between $0.90$ and $1.15$ times the critical norm changes it by a factor of $7.3$. Starting the training from rescaled weights of small norm does not bring grokking forward either: the norm returns towards the critical one.

```quote
An Omnigrok-style low-norm initialization (rescaling the initial weights, then training freely) is washed out: the norm relaxes back toward $\|W\|_{c}$ and grokking occurs on the free timescale rather than being accelerated by the low start [...] a one-shot global rescale to $\rho\,\|W\|_{c}$ that is then released leaves the grokking time nearly flat across $\rho\in[0.70,1.30]$ (median $T_{\mathrm{grok}}$ moves only $1.2\times$, staying within $\sim\!15\%$ of the free control), whereas a sustained hold of the same norm spans $7.3\times$ over the narrower range $\rho\in[0.90,1.15]$. A one-shot $0.8\times$ scaling of any single parameter group (embedding, hidden, or output) likewise leaves $T_{\mathrm{grok}}$ within $\sim\!3\%$ of the control.
```

## Method

The network has embeddings of dimension 128, 256 hidden units and [[GELU]], and starts from weights with a standard deviation of one over the square root of the fan-in. The reference run uses learning rate $10^{-3}$ and weight decay 1. The grokking time is the first step with test accuracy at least $0.9$, and memorisation is training accuracy at least $0.99$. An intervention and its control share the initialization, the split of the data and the trajectory before the intervention. The one-shot variant applies the projection of [[Clamping the weight norm after memorisation makes grokking delay exponential in the held norm|the clamp experiment]] at one fixed step after memorisation and before grokking, and then trains freely. A further variant multiplies one group of weights, the embedding, the hidden or the output weights, by $0.8$ once; the grokking time stays within about 3% of the control. The low-norm start rescales the initial weights and then trains freely. The paper uses 12 to 16 seeds in general. It does not state the modulus or the number of seeds for these variants, nor the loss.

## Remarks

- The contradiction concerns one sentence of the account: that a network which starts below the critical norm generalizes fast whatever the regularization. Here a low start left the grokking time as it was. The source shows this in a figure and gives neither the scale of the start nor the grokking times.
- The free runs point the same way. At modulus 59 the stated initialization gives a weight norm of about 20, while the source measures a critical norm of 54.5. The free runs therefore start well below the critical norm, rise above it while they memorise, and still generalize late. The source reports the rise and the critical norm (Sections 4 and 5); the initial norm and the comparison are this wiki's calculation from the sizes of the layers.
- The one-shot rescaling does not contradict that account, since the norm returns. It is hard to square with a delay that depends only on the norm at one moment after memorisation, such as the delay law in [[khanh2026norm]]: a rescaling to $0.70$ times the critical norm should then remove most of the delay. This is this wiki's reading. [[khanh2026firstpassage]] also asks that the weights have turned by a threshold angle, which a common rescaling does not change. In its transformer, multiplying all weights by $0.9$ once at memorisation changed the median delay by 80 steps, with a 95% confidence interval from $-353$ to $419$ over three seeds (Section 6.5).
- The source concludes that the norm in which the network is held during the relaxation sets the time, and not a single crossing of a value.
- The delay is defined by thresholds on accuracy. The test loss is not described for these runs.
