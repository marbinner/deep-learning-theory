---
type: result
summary: "From a checkpoint that gradient flow reached on a source task, SGD needs samples and a batch that grow exponentially with the time of pretraining to learn the target task, unless it runs for exponentially many steps."
rigor: proved
kind: corollary
provenance: published
source: "[[zhao2026rare]]"
locator: "Corollary 5, Section 5"
assumes: ["[[Two trainable ReLU units on inputs in the plane]]", "[[Inputs uniform on a disk in the plane]]", "[[A one-direction source task followed by a radial target task]]", "[[Two ReLU units start with positive output weights on opposite sides of the source direction]]", "[[Squared loss]]", "[[L2 regularization (definition)]]", "[[Stochastic gradient descent (definition)]]", "[[Online batches from the data distribution]]", "[[Small constant learning rate]]", "[[Fixed finite width]]"]
shows: ["[[Loss of plasticity]]"]
uses: ["[[After long pretraining SGD fails for exponentially long on a task that gradient flow learns]]", "[[Gradient flow (definition)]]", "[[Population risk]]"]
about: ["[[Loss of plasticity]]", "[[Lifetime of a diffusion approximation to SGD]]"]
models: ["[[Two-layer network]]"]
review: draft
---

Take the two tasks and the network of [[After long pretraining SGD fails for exponentially long on a task that gradient flow learns]], with weight decay $\lambda$. Train on the source task by gradient flow for a time $T \ge T_0$. From this one checkpoint train on the target task by SGD with a batch of size $B$, a small learning rate $\eta$ and $N$ steps. The probability that the target risk falls to $0.4$ or less at one of these steps is at most

$$C B \, \mathrm{e}^{-\lambda T} \min\{ N, 1/\eta \} + C (N + 1) \, \mathrm{e}^{-c/\eta}$$

for positive constants $C$ and $c$ that do not depend on $B$, $N$, $T$, $\eta$ or the start. Gradient flow from the same checkpoint reaches the risk $0.4$ after a time that is linear in $T$.

So as long as $N$ is far below $\mathrm{e}^{c/\eta}$, success with a fixed probability needs a number of samples $N B$ of at least the order $\mathrm{e}^{\lambda T}$, and a batch size $B$ of at least the order $\eta \, \mathrm{e}^{\lambda T}$. More steps do not replace a larger batch.

```quote
Let $\theta_{s}^{\rm GF}(T)$ be the source GF checkpoint from $\theta_{0}\in K$, and let $\theta_{n}^{\rm SGD}$ be target SGD started at $\theta_{s}^{\rm GF}(T)$. [...] while target GF from the same checkpoint reaches $0.4$ at the time given by (3). [...] Neither condition is sufficient, since a sampled disagreement need not trigger escape.
```

> [!notation]
> - $T$ — the duration of the source phase.
> - $N$ — the number of steps of SGD on the target task.
> - $C$, $c$ — positive constants.

## Proof

In the source, Section 5. Gradient flow on the source task brings the two units to an angle of order $\mathrm{e}^{-\lambda T}$. The bound on the probability of drawing an input that tells them apart then applies from that angle.

## Remarks

- The two conditions are necessary and not sufficient.
- The learning rate enters the condition on the batch because a smaller step lets more samples pass before weight decay has brought the units closer still.
