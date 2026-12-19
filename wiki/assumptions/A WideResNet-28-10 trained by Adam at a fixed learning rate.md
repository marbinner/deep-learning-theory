---
type: assumption
summary: A WideResNet of depth 28 and widen factor 10 trained with the Adam optimizer at a fixed learning rate of 0.001, the network the source's CIFAR-10 transfer experiment trains on a pruned subset.
axis: algorithm
source: "[[toneva2019empirical]]"
locator: "Section 6, Appendix 9"
review: draft
---

The network is a WideResNet of depth $28$ and widen factor $10$, trained with the [[Adam|Adam optimizer]] at a learning rate of $0.001$. The source uses it on [[CIFAR-10]], on truncated data sets selected by the ResNet18's forgetting-count ordering, and states no epoch count, batch size, weight decay or schedule for that run.

```quote
The second one is a WideResNet (Zagoruyko & Komodakis, 2016), with a depth of 28 and a widen factor of 10. [...] The WideResNet is trained using Adam (Kingma & Ba, 2014) and a learning rate of $0.001$.
```

## Remarks

- The source states no epoch count, batch size or weight decay for this run, and no dropout: the learning rate and the optimizer are all it gives (lines 640, 674).
- This is the optimizer and the learning rate the source gives (lines 674, 640) for the WideResNet of the transfer measurement of [[Forgetting orderings transfer across architectures and epochs]]; it states no epoch count, batch size or schedule for the run on the pruned subset. The ResNet18 whose ordering selects that subset is trained by [[A ResNet18 classifier trained by stochastic gradient descent with Nesterov momentum and a divided learning rate]], and this note does not cover it.
- "At a fixed learning rate" in the name of this note is the wiki's reading of "a learning rate of $0.001$" with no schedule stated; the source states no schedule either way.