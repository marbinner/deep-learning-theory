---
type: assumption
summary: The toy model is trained for 30,000 steps by Adam with default PyTorch settings, no weight decay, and a cosine decay learning-rate schedule with warm-up.
axis: algorithm
source: "[[guo2026emergent]]"
locator: "Appendix B"
review: draft
---

The toy-model experiments are trained for 30,000 steps with the Adam optimizer using the default PyTorch settings and no weight decay. Each step uses a fresh batch of size equal to the total number of features, sampled from the data distribution, so training is on the input ensemble rather than a fixed dataset. The learning rate follows a cosine decay schedule, rising to a maximum over a warm-up and decaying to a final value.

```quote
Batch size: set to be $n$ in each case.
[...]
Total training steps: 30000 (tested up to 50000, which does not change any result; see Sec. C.1.1)
[...]
Optimizer: Adam (Kingma and Ba, 2017) with the default PyTorch settings ($\beta_{1}=0.9$, $\beta_{2}=0.999$, $\epsilon=10^{-8}$, no weight decay).
[...]
Learning rate: dynamically adjusted using cosine decay scheduling
[...]
where warm-up time $t_{1}=2000$, step number of learning rate decay $t_{2}=20000$, and final learning rate $l_{{\rm fnl}}=0.0002$, the maximal learning rate $l_{{\rm max}}=20l_{{\rm fnl}}$.
[...]
A new batch is randomly sampled from the data distribution at every step, so the model is trained on the input ensemble instead of a fixed dataset.
```

## Remarks

The source gives the warm-up time as 2,000 steps, the end of decay as 20,000 steps, a final learning rate of 0.0002 and a maximal learning rate of twenty times that final value.
