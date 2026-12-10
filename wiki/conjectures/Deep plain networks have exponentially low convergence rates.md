---
type: conjecture
summary: Deep plain networks may have convergence rates that fall exponentially with depth, which is the source's conjecture for the degradation problem it observes and does not explain.
provenance: published
source: "[[he2016deep]]"
locator: "Section 4.1"
status: open
uses: ["[[Residual connection]]"]
architectures: ["[[Convolutional networks]]"]
about: ["[[Residual connections]]"]
review: draft
---

The source observes that a plain convolutional network of 34 layers trains worse than one of 18 on [[ImageNet]] ([[A plain convolutional network of 34 layers has a higher training error than one of 18 on ImageNet]]) and that the deep plain nets on [[CIFAR-10]] show a higher training error when going deeper ([[Deep plain convolutional networks show a degradation problem]]), argues that the cause is not vanishing gradients because its plain networks have batch normalization and healthy backward gradient norms, and conjectures that the deep plain nets "may have exponentially low convergence rates, which impact the reducing of the training error". It reports that tripling the number of iterations does not remove the degradation, and it leaves the reason to future work.

```quote
So neither forward nor backward signals vanish. [...] We conjecture that the deep plain nets may have exponentially low convergence rates, which impact the reducing of the training error33 3 We have experimented with more training iterations (3$\times$) and still observed the degradation problem, suggesting that this problem cannot be feasibly addressed by simply using more iterations.. The reason for such optimization difficulties will be studied in the future. [...] The reason for such optimization difficulties will be studied in the future.
```

## Evidence

- The evidence is the observation itself, [[Deep plain convolutional networks show a degradation problem]] and [[A plain convolutional network of 34 layers has a higher training error than one of 18 on ImageNet]]: the training error of the deeper plain network is higher throughout training on both data sets, and a third of the iterations again does not close the gap.
- What is ruled out is vanishing forward and backward signals, by the presence of batch normalization and by the measured norms of the backward gradients; the source reports neither quantity as a function of depth, so the argument excludes one explanation and does not measure the rate it proposes.
- Nothing in the paper states a model, a bound or a computation of a convergence rate. The conjecture is a place-holder for a mechanism, and the wiki has no result that proves or refutes it.

## Remarks

- The conjecture is about plain networks and says nothing about why the residual form is faster; the source's own account of that is the reformulation hypothesis of [[The responses of the residual functions of a trained residual network are small]], which is also not proved.
- The setting is the one of the observation: convolutional networks with batch normalization trained by stochastic gradient descent with momentum on [[ImageNet]] and on [[CIFAR-10]]. A conjecture names no part of the setup that it does not state, and this one states none beyond the architecture, so no condition is named here.