---
type: definition
kind: object
family: token-mixer
summary: "A token mixer that replaces attention with a recurrence of implicitly parametrized long convolutions and element-wise gating of input projections, of order N."
axis: architecture
source: "[[poli2023hyena]]"
locator: "Section 3.1, Remark 3.1 and Eq. (7)"
mechanism: convolution
cost-in-length: "other"
review: draft
---

The **Hyena operator** of order $N$ is a data-controlled token mixer that maps an input sequence $u$ of length $T$ (here $T$ is the sequence length, not the depth of the network) to an output through a recurrence of $N$ interleaved long convolutions and element-wise gates: given $N+1$ linear projections of the input, $v$ and $g^{1}, \dots, g^{N}$,

$$y = g^{N} \odot \bigl( h^{N} * ( g^{N-1} \odot ( h^{N-1} * ( \cdots ) ) ) \bigr),$$

where $\odot$ is entry-wise multiplication, $h^{n}$ is the implicitly parametrized causal filter of the $n$-th convolution, and $*$ is convolution applied through the FFT, so that the operator is applied to the whole sequence at cost $O(N T \log_2 T)$ in the length. Each filter is itself computed from position by a small learned feed-forward network, $h^{n}_{t} = \mathrm{Window}(t) \cdot \varphi(\mathrm{FFN}(\gamma(t)))$, where $\gamma$ is a positional encoding, $\mathrm{FFN}$ is the network and $\varphi$ is its periodic (sine) activation, which keeps the number of filter parameters independent of $T$; the gating projections make the whole map data-controlled, the entries of the operator a function of $u$ as in [[Multi-head attention]], but realized as a factorization into diagonal (gated) and Toeplitz (convolution) matrices rather than as a softmax.

> [!notation]
> - $u$ — the input sequence the operator acts on, a vector of length $T$ in each channel.
> - $v$ — the projection of the input that takes the role of the value in the paper: the sequence the convolutions and gates act on, so that the operator is linear in $v$.
> - $g^{n}$ — the projection of the input that acts as the gate before the $n$-th convolution; the paper writes it `x^{n}`.
> - $T$ — the length of the sequence the operator acts on; the paper writes `L`.
> - $N$ — the order of the Hyena operator: the number of times the recurrence interleaves a long convolution with a gate.
> - $h^{n}$ — the filter of the $n$-th long convolution of the recurrence, a causal sequence of length $T$; $h^{n}_{t}$ its value at position $t$.
> - $\mathrm{Window}$ — the window function that multiplies the output of the filter network to shape the filter, for instance towards exponential decay. The source writes `Window`.
> - $\mathrm{FFN}$ — the small learned feed-forward network that computes the filter values from the positional encoding; its activation $\varphi$ is periodic (sine). The source writes `FFN`.
> - $\gamma$ — the positional encoding whose value at position $t$ is the input of the filter network.

```quote
The time complexity of a $\sf Hyena$ recurrence is $\mathcal{O}(NL\log_{2}L)$. The input-output map can be rewritten as [...] where each convolution is performed through the Fourier domain in $\mathcal{O}(L\log_{2}L)$.
```

## Remarks

- The paper writes the recurrence with `·` for the entry-wise product and `*` for the convolution, and defines the operator in matrix form: the output is $v$ acted on by a data-controlled matrix, the product of the diagonal gating matrices of the projections and the Toeplitz matrices of the filters, taken in the order gate, convolution, and so on from the last projection to the first; the paper's `D`, the width, is $m$ in this wiki, and its `L`, the sequence length, is $T$ here.
- Generalizes two earlier mechanisms: the H3 mechanism is Hyena of order 2 and the gated state space model (GSS) is Hyena of order 1, with the convolutions parametrized by state-space models.
- The cost of one channel is $O(N T \log_2 T)$; the paper states the cost of processing the whole input as $O(N m T(\log_2 T + m))$ (Proposition 3.2), against the $O(T^2)$ of softmax attention.
- The value of `cost-in-length` is `other` rather than `log-linear` because the cost $O(N T \log_2 T)$ carries the extra $\log_2 T$ factor on top of the linear factor, $O(T \log_2 T)$ per channel at fixed order $N$; the paper calls the operator subquadratic.
- `state` and `key-value-sharing` are left out: the paper states that Hyena has no heads — each channel carries its own data-controlled matrix — and says nothing about what the operator keeps of the past while generating.
