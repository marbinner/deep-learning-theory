---
type: assumption
summary: "The discriminator and generator are trained with the logistic losses log(1+exp(-s(real)))+log(1+exp(s(generated))) and the opposite-sign generator loss."
axis: objective
source: "[[lin2018pacgan]]"
locator: "Section 3.1"
review: draft
---

In the synthetic experiments the discriminator and generator are trained with the logistic losses

$$\log(1+\exp(-s(\text{real data})))+\log(1+\exp(s(\text{generated data})))$$

for the discriminator and

$$\log(1+\exp(s(\text{real data})))+\log(1+\exp(-s(\text{generated data})))$$

for the generator.

> [!notation]
> - $s$ — the discriminator's real-valued score on a sample; the source writes it `D`.

```quote
The discriminator’s loss function is $\log(1+\exp(-D(\text{real data})))+\log(1+\exp(D(\text{generated data})))$.
The generator’s loss function is $\log(1+\exp(D(\text{real data})))+\log(1+\exp(-D(\text{generated data})))$.
```

## Remarks

- The source applies Adam with one update of each network per mini-batch after these losses (Section 3.1). Packing changes the discriminator's input from one sample to several jointly labelled samples but leaves these losses unchanged.
