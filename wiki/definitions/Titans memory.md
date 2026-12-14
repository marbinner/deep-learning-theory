---
type: definition
kind: object
family: token-mixer
aliases: [Long-term memory module, LMM, Titans long-term memory]
summary: "A token mixer whose state is the weights of a neural memory, updated at each token by a step of gradient descent on an associative-memory loss with momentum and a forgetting gate, and still learning at test time."
axis: architecture
source: "[[behrouz2025titans]]"
locator: "Section 3.1, Eqs. (8)-(15)"
mechanism: recurrent
cost-in-length: linear
state: fixed
review: draft
---

A **Titans memory** (the source calls the module a long-term memory module, `LMM`) is a token mixer whose state is the weight matrix $\mathcal{M}_t$ of a neural network that the sequence of tokens is fed to as one online learning problem. At each token $t$ it takes a step of gradient descent on the associative-memory loss between what the memory maps the key $c_t$ of the token to and its value $v_t$; the step carries a momentum term that collects the surprise of the recent tokens and a data-dependent forgetting gate that scales the previous weights:

$$\mathcal{M}_t = (1-\alpha_t)\,\mathcal{M}_{t-1} + g_t, \qquad g_t = \kappa_t\, g_{t-1} - \nu_t\, \nabla \operatorname{loss}(\mathcal{M}_{t-1}; z_t),$$

with the loss of one token

$$\operatorname{loss}(\mathcal{M}_{t-1}; z_t) = \lVert \mathcal{M}_{t-1}(c_t) - v_t \rVert^2,$$

where $z_t$ is the token, mapped to the key $c_t$ and the value $v_t$ by linear maps of the architecture, $\kappa_t$ is a data-dependent decay of the momentum, $\nu_t$ the data-dependent step size of the gradient, and $\alpha_t \in [0,1]$ the gate that decides how much of the past is forgotten: $\alpha_t \to 0$ leaves the past abstraction untouched and $\alpha_t \to 1$ clears the memory. Retrieval is a forward pass of the memory without weight update, $r_t = \mathcal{M}^{\star}(q_t)$, with $q_t$ the query that a linear map assigns to the token. The weights of the memory are updated as the sequence arrives, at test time as well, and it is this test-time learning that the source sets the module apart from the memory models it reviews: those are "based on fixed parameters at test time, lacking test time adaption" (Appendix A.3). The source states that training the memory module requires $O(N)$ FLOPs, $N$ the length of the sequence (Section 3.2), and reports that all the models it trains scale linearly with respect to the context length (Section 5.5); the state is the module itself and does not grow with the sequence.

> [!notation]
> - $\mathcal{M}_t$ — the memory at token $t$: the weights of the neural memory module after the update of token $t$. The source writes `ℳ_t`, and $\mathcal{M}^{\star}$ the same module in a forward pass without weight update.
> - $g_t$ — the surprise state at token $t$: the momentum of the update, carrying the past and the momentary surprise. The source writes `S_t`; the wiki reserves `$S$` for the training sample, so the surprise takes `$g$` here.
> - $\alpha_t$ — the forgetting gate at token $t$, in $[0,1]$: it scales the previous memory, deciding how much of the past is forgotten. The source writes `\alpha_t`.
> - $\kappa_t$ — the decay of the surprise at token $t$, a function of the token: it scales the past surprise carried by $g_{t-1}$. The source writes `\eta_t`, which the wiki reserves for the learning rate.
> - $\nu_t$ — the step size of the gradient at token $t$, a function of the token: it scales how much of the momentary surprise enters $g_t$. The source writes the step size `\theta_t`, which the wiki reserves for the trainable parameters.
> - $\operatorname{loss}(\mathcal{M}_{t-1}; z_t)$ — the loss of the memory on token $z_t$: the squared distance between what the memory maps the key of the token to and its value. The source writes the loss `\ell`; the wiki writes `$\ell$` for the loss on one example of a training sample and `$R$` for a risk, and this is a loss of its own on one token of the sequence.
> - $c_t$ — the key of token $t$, the symbol of [[Linear attention model (definition)]]; the source writes `\mathbf{k}_t` and forms it by a linear map of the token.
> - $q_t$ — the query of token $t$, the symbol of [[Linear attention model (definition)]]; the source writes `\mathbf{q}_t`.
> - $v_t$ — the value of token $t$, the symbol of [[Linear attention model (definition)]]; the source writes `\mathbf{v}_t`.
> - $z_t$ — the token at position $t$ of the sequence the memory reads: the wiki's `$x$` is the input of a training example, and this note reads a sequence, so the tokens take `$z$`. The source writes `x_t`.
> - $r_t$ — the output of the memory at token $t$: the retrieval of the memory on the query $q_t$. The source writes `y_t`, which the wiki reserves for the label.
> - $N$ — the length of the sequence: the number of tokens the memory reads, as in the $O(N)$ cost of Section 3.2. The source writes `N`.

```quote
When dealing with very large sequences (e.g., millions of tokens), it is crucial to manage which past information should be forgotten–even with a deep or a very large matrix-valued memory. To this end, we use an adaptive forgetting mechanism that allows the memory to forget the information that is not needed anymore, resulting in better managing the memory's limited capacity. [...] where α t ∈ [0, 1] is the gating mechanism that flexibly controls the memory; i.e., decides how much information should be forgotten.
```

## Remarks

- The rule above is Eqs. (13)-(14) of the source, the full update with the forgetting gate. Without the gate it is Eqs. (9)-(10): $\mathcal{M}_t = \mathcal{M}_{t-1} + g_t$ with the same $g_t$, and the source notes that this is gradient descent with momentum, $g_t$ being the momentum, which acts as a memory of surprise across the sequence. A first form, Eq. (8), drops the momentum: $\mathcal{M}_t = \mathcal{M}_{t-1} - \nu_t \nabla \operatorname{loss}(\mathcal{M}_{t-1}; z_t)$, the surprise being the gradient with respect to the input — the larger the gradient, the more different the input data is from the past data.
- The memory module itself is an MLP: the source focuses on simple MLPs with at least one layer, and aligns its choice with the theoretical result that MLPs with at least two layers are strictly more expressive than linear models (Hornik et al., 1989, as cited by the source); it reports in Section 5.5 that deeper memory modules are more effective in practice, and in Appendix C argues that a deep module has higher expressive power than the linear (matrix-valued) memory that DeltaNet and Gated DeltaNet are limited to.
- The update is read as one step of meta-learned optimization: Section 3.2 shows the inner loop is mini-batch gradient descent with momentum and weight decay, and rewrites it chunkwise with matrix multiplications and a parallel associative scan so that training is fast; Appendix C shows that in a general case the forget mechanism is equivalent to a weight decay on the memory, and Section 3.1 notes that it is closely related to the gating mechanism in modern recurrent models. $\alpha$, $\kappa$ and $\nu$ may be made functions of a chunk instead of of each token, at the cost of expressive power, and the experiments keep them functions of tokens.
- In the Titans architectures the module is combined with attention in three ways (Section 4): memory as a context (MAC), memory as a gate (MAG) with [[Sliding-window attention]], and memory as a layer (MAL), where the memory precedes the sliding-window attention; one variant uses the module alone as a sequence model. Each variant also prepends a set of learnable input-independent parameters, the persistent memory, to the sequence (Section 3.3). At test time the long-term memory keeps updating its weights, the attention acts as an in-context learner, and the persistent memory is fixed.
- The source relates the module to the gated delta rule of [[Gated DeltaNet]] and to the [[Test-time training layer|test-time training layer]] in Appendix C: the delta rule and the TTT layer rest on momentary surprise only, while this module carries the surprise of recent tokens in its momentum, and the forget gate is what the source says the TTT layers lack.
- The source writes the key and the query of a token in bold, `k_t` and `q_t`; the definition above uses the wiki's $c_t$ and $q_t$ of [[Linear attention model (definition)]], and writes the token $z_t$ for its `x_t` and the output $r_t$ for its `y_t`, because the wiki reserves `x` for the input of a training example and `y` for its label. The loss above is the loss of the source, written with the wiki's $c_t$ for its key.
- The source states no closed form for the state of a deep module: the chunkwise form of Section 3.2 is written out for the case where the memory is linear, and the process for an MLP is said to be similar.
- The module has no heads of its own to share keys and values between, so `key-value-sharing` is left empty; the source says nothing on the point. In the MAG and MAL variants the queries, keys and values are linear projections of the input followed by a short convolution and the SiLU activation, L2-normalized, as in the blocks of [[Gated DeltaNet]] (Section 4.4).
