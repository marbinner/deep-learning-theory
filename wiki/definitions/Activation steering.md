---
type: definition
kind: procedure
axis: algorithm
summary: Modifying a model's activations during a forward pass by adding a vector to them at a chosen layer, so that the output changes in a chosen direction without any parameter being updated.
source: "[[turner2023steering]]"
locator: "Abstract and Section 3"
review: draft
---

**Activation steering** modifies a model's forward pass: at a chosen layer $l$, a vector $u$ in the activation space is added to the residual stream activation $h^{(l)}$,

$$h^{(l)} \leftarrow h^{(l)} + \kappa\, u,$$

with a coefficient $\kappa \in \mathbb{R}$, and the forward pass continues with the modified activation. The parameters of the model are unchanged, so the intervention costs one forward pass and can be applied or removed per request. The vector $u$ is called a **steering vector**, and $\kappa$ the multiplier or the strength of the intervention.

The procedure needs three choices: which vector to add, at which layer, and with which coefficient. A method of steering is a rule for the first of these; the other two are usually found by a search on held-out inputs.

```quote
To reduce this gap, we introduce activation engineering: the inference-time modification of activations in order to control (or steer) model outputs.
```

> [!notation]
> - $u$ — the steering vector: the vector added to the activations.
> - $h^{(l)}$ — the activation vector of the residual stream at layer $l$, at one token position.
> - $\kappa$ — the multiplier: the coefficient by which the steering vector is scaled before it is added.

## Remarks

The source calls the procedure *activation engineering* and describes it as the inference-time modification of activations. This note writes "steering" for the same idea, because that is the name the methods below use for it, and keeps the source's word in this remark.

The wiki files the intervention under the `algorithm` part of the setup: it is part of how an output is produced, like the optimizer and the stopping time, and not a change to the parameters. The source adds the vector to the activation vector of the residual stream, the sequence of intermediate vectors that each layer reads and writes; the definitions below name the vector, the layer and the coefficient for the methods they describe.
