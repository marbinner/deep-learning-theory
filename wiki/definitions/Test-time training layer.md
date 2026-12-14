---
type: definition
kind: object
family: token-mixer
aliases: [TTT layer, TTT]
summary: "A sequence modeling layer whose hidden state is the weights of a model trained by a step of self-supervised learning on each token, so that the state is updated by training even on test sequences."
axis: architecture
source: "[[sun2025learning]]"
locator: "Subsections 2.1 and 2.3, Eqs. (1)-(5)"
mechanism: hybrid
cost-in-length: linear
state: fixed
key-value-sharing: none
review: draft
---

A **test-time training (TTT) layer** reads a sequence of tokens $x_1, \dots, x_T$ one token at a time and carries its history in the weights $h_t$ of a model $F$, which is updated by a step of self-supervised learning at every token:

$$h_t = h_{t-1} - \eta\, \nabla\, \ell(h_{t-1}; x_t), \qquad z_t = F\!\left(q_t; h_t\right),$$

starting from $h_0$, where $\eta$ is the learning rate of the inner step, $\ell$ is a self-supervised loss of the token itself, and $q_t = Q x_t$ is a learned projection of the token that the state reads. With the reconstruction loss of the source, on a learned training and label view $c_t = C x_t$ and $v_t = V x_t$, the loss is

$$\ell(h; x_t) = \bigl\lVert F\!\left(c_t; h\right) - v_t \bigr\rVert^2 ,$$

so the state is the compressed form of the context so far: it remembers the inputs that produce large gradients. Because the layer trains a different sequence of weights for every input sequence, even on test sequences, it is called a test-time training layer. Its state has the size of $F$'s weights and does not grow with the sequence, and generating a sequence takes time linear in $T$.

> [!notation]
> - $T$ — the length of the sequence, in tokens.
> - $h_t$ — the hidden state of the layer after token $t$: the weights of the inner model $F$, updated at every token. The source writes `W_t`.
> - $z_t$ — the output of the layer at token $t$. The source writes `z_t`.
> - $F$ — the inner model of the layer: the model whose weights $h_t$ are the state, a linear model or a small neural network. The source writes `f`.
> - $q_t$ — the input that the inner model reads at token $t$: a learned projection $Q$ of the token. The source writes the projection `theta_Q`.
> - $c_t$ — the training view of the loss at token $t$: a learned projection $C$ of the token. The source writes the projection `theta_K`.
> - $v_t$ — the label view of the loss at token $t$: a learned projection $V$ of the token. The source writes the projection `theta_V`.
> - $Q$, $C$, $V$ — the learned projections of the token that the layer reads, trains and labels: the test, training and label views of the source, which the outer loop optimizes.

```quote
Our key idea is to use self-supervised learning to compress the historic context $x_{1},\dots,x_{t}$ into a hidden state $s_{t}$, by making the context an unlabeled dataset and the state a model. Concretely, the hidden state $s_{t}$ is now equivalent to $W_{t}$, the weights of a model $f$, which can be a linear model, a small neural network, or anything else. The output rule is simply: $$z_{t}=f(x_{t};W_{t}).$$ [...] The update rule is a step of gradient descent on some self-supervised loss $\ell$: $$W_{t}=W_{t-1}-\eta\,\nabla\ell(W_{t-1};x_{t}),$$ with learning rate $\eta$. [...] Even at test time, our new layer still trains a different sequence of weights $W_{1},\dots,W_{T}$ for every input sequence. Therefore, we call it the Test-Time Training (TTT) layer.
```

## Remarks

- The source writes the hidden state `$s_{t}$` and, from Subsection 2.1 on, identifies it with `$W_{t}$`; the formulas above are Eqs. (1) and (2) of the source with the output rule of Eq. (5), in which the inner model reads the test view $q_t$. The source writes its inner gradient as `$\nabla\ell$`; the formula above writes it $\nabla\, \ell$ and says below what it is taken with respect to. The source's outer-loop parameters are written `$\theta$` with subscripts; this note writes them $Q$, $C$ and $V$, to keep them apart from the wiki's $\theta$, the trainable parameters of the network. The wiki's letters `$x$`, `$\ell$` and `$\eta$` already stand for the input, the loss and the learning rate, so this note keeps them for that meaning.
- The self-supervised task is learned by the outer loop, the training of the network around the layer: $Q$, $C$ and $V$ are learned projections of the token, the training and label views low-rank as the source says (Subsection 2.3 of the source). The inner loop optimizes only the state $h_t$, which is a hidden state and not a parameter of the layer.
- Two instantiations are proposed, TTT-Linear, with a linear model as $F$, and TTT-MLP, with a two-layer MLP; both contain a layer normalization and a residual connection inside $F$ for stability (Subsection 2.7). The hidden state can also be a nonparametric learner: with a linear model, batch gradient descent with learning rate $1/2$ and zero initial state the layer computes exactly [[Linear attention model (definition)|linear attention]], and with the Nadaraya-Watson estimator it computes exactly self-attention (Theorems 1 and 2).
- The naive update rule cannot be parallelized, so the experiments use mini-batch gradient descent over tokens, taking all gradients of a batch of $b$ tokens at the weights at its start, with $b = 16$; a dual form that never materializes the intermediate weights trains more than $5\times$ faster on the paper's TPUs (Subsections 2.4 and 2.5). The layer trains end to end with the rest of the network, which has the same interface as an RNN layer or self-attention (Subsection 2.2).
- `state` is `fixed`: the hidden state has the size of the inner model's weights, so it does not grow with the sequence, unlike the key-value cache of self-attention (Figure 3 of the source). `cost-in-length` is `linear`: the update rule and the output rule take constant time per token in the naive form, and the dual form computes the whole layer with matrix products (Subsections 2.4 and 2.5). `key-value-sharing` records none: the layer has no key-value heads; the source says its projections $C$ and $V$ are analogous to the Key and Value parameters of self-attention, and that the subscript of the training view hints at that connection, but the property does not name them.
- `mechanism` is recorded as `hybrid`, the schema's value for a mechanism outside its other four: the layer mixes the tokens by training, a gradient step on a self-supervised loss, rather than by attention, a recurrence, a state-space update or a convolution.
- At 125M to 1.3B parameters on the Pile at 2k, TTT-Linear has comparable perplexity to Mamba, the lines mostly overlapping, while TTT-MLP performs slightly worse under large FLOP budgets; at 8k both TTT-Linear and TTT-MLP perform significantly better than Mamba. On Books3, Mamba is slightly better than TTT-Linear at 2k, while both TTT-Linear and TTT-MLP are better than Mamba at 32k, and the advantage of the TTT layers over Mamba widens as the context grows (Sections 3.1 and 3.2 of the source). These are the experiments of the paper's first version, on these datasets and sizes.