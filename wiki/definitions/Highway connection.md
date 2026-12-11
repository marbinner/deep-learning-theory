---
type: definition
kind: object
family: connection
summary: A connection that mixes the input of a layer with the layer's own output by a gate learned from the input, so that a block sits between a plain layer and a pass-through.
axis: architecture
source: "[[srivastava2015highway]]"
locator: "Section 2, Eq. (3)"
topology: gated
streams: 1
mixing: input-dependent
constraint: "The carry gate is one minus the transform gate, so the two mix the input and the output with weights that sum to one; the gate is a sigmoid, so its components stay strictly between 0 and 1 and neither limit is reached exactly."
review: draft
---

A **highway connection** gives the output of a layer a transform gate learned from the input that decides how much of the input passes straight through and how much the layer transforms, so that the block sits between a plain layer and a pass-through. With $x$ the input of the layer, $h(x)$ the transformation the layer computes and $\hat{t}(x)$ its transform gate, a value in $(0,1)$ of the same shape as $x$, the output of the block is

$$y = h(x)\, \hat{t}(x) + x\,\bigl(1 - \hat{t}(x)\bigr),$$

the first term the part the layer transforms and the second the part it carries through untouched. The gate is a sigmoid of an affine map of the input, $\hat{t}(x) = \sigma\bigl(\hat{W} x + \hat{b}\bigr)$, with its own weights $\hat{W}$ and bias $\hat{b}$: how much of the output is transformed is a function of the input, which the source says lets the layer vary its behavior smoothly between the plain layer and the pass-through. In the two limits $\hat{t}(x) = 0$ and $\hat{t}(x) = 1$ the block is the pass-through $y = x$ and the plain layer $y = h(x)$; because the gate is a sigmoid and takes values strictly between $0$ and $1$, neither limit is reached exactly. The source sets the bias $\hat{b}$ negative at initialization, so that the network starts biased towards carrying its input through, and reports that highway networks of up to 100 layers can still be optimized well, where plain networks of the same depth and roughly the same number of parameters become increasingly difficult to train as depth grows ([[Highway networks of up to 100 layers train where plain ones do not]], [[srivastava2015highway]]). A highway layer thus sits between a plain layer and a pass-through, the two ends of the gate, and the learned gate is what distinguishes it from the [[Residual connection]], whose added path is fixed.

```quote
For a highway network, we additionally define two non-linear transforms $T(\mathbf{x},\mathbf{W_{T}})$ and $C(\mathbf{x},\mathbf{W_{C}})$ such that [...] We refer to $T$ as the transform gate and $C$ as the carry gate, since they express how much of the output is produced by transforming the input and carrying it, respectively. For simplicity, in this paper we set $C=1-T$, giving $$\mathbf{y}=H(\mathbf{x},\mathbf{W_{H}})\cdotp T(\mathbf{x},\mathbf{W_{T}})+\mathbf{x}\cdot(1-T(\mathbf{x},\mathbf{W_{T}})).$$ (3) [...] The dimensionality of $\mathbf{x},\mathbf{y},H(\mathbf{x},\mathbf{W_{H}})$ and $T(\mathbf{x},\mathbf{W_{T}})$ must be the same for Equation (3) to be valid.
```

> [!notation]
> - $h$ — the transformation that the layer computes, a function of its input; the source writes it `H(x, W_H)`.
> - $\hat{t}$ — the transform gate: a function of the input with values in $(0,1)$ that says how much of the output is produced by transforming the input; the source writes it `T(x, W_T)`.
> - $\hat{W}$, $\hat{b}$ — the weight matrix and the bias vector of the transform gate.

## Remarks

- The source writes the input `x`, the output `y`, the transform `H(x, W_H)` and the transform gate `T(x, W_T)`; here they are $x$, $y$, $h$ and $\hat{t}$, the last a function of $x$ alone because its bias $\hat{b}$ is a parameter and not an argument of the layer. The source writes the weight matrix of the gate as `W_T` and its bias as `b_T`; here they are $\hat{W}$ and $\hat{b}$, whose hats mark that both are learned with the gate rather than being parameters of the layer itself.
- The transform $h$ may be any parameterized non-linear transform, an affine map followed by an activation or not (Section 2 of the source); the MNIST experiments take it to be ReLU or tanh (Section 3.1), and the convolutional CIFAR-10 networks a rectified linear activation with sigmoid gates (Section 3.2).
- Where the width of the input and the output of the block would differ, the source replaces $x$ by a subsampled or zero-padded copy of it, or puts a plain layer first that changes the dimensionality, which is the alternative its experiments use (Section 2.1). The formula above assumes the two widths are equal, as the source requires for it to be valid.
- The general form of the source gives the transform gate and the carry gate as two separate functions of the input, written `T` and `C`, and sets the carry gate to one minus the transform gate only "for simplicity" (Section 2); a connection with two free gates is outside this definition.
- The transform-gate bias starts at a negative value, which the source says makes the network initially biased towards carrying its input through, a scheme independent of the form of $h$ and inspired by the biasing of the gates of a long short-term memory network (Section 2.2). The source's account of how the gate is used is an inspection of trained networks: most biases move further down during training, the gate activity is sparse and varies strongly with the input, and most block outputs stay constant over many layers, which the source reads as information passing "almost unchanged through many layers" (Section 4). The empirical finding above is about optimization, and the source states no theorem.
