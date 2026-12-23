---
type: paper
title: "The Dual Form of Neural Networks Revisited: Connecting Test Time Predictions to Training Patterns via Spotlights of Attention"
authors: [Kazuki Irie, Róbert Csordás, Jürgen Schmidhuber]
year: 2022
venue: "International Conference on Machine Learning (ICML) 2022"
arxiv: "2202.05798"
summary: "Writes a linear layer trained by gradient descent as its start plus the recorded error signals of the training, weighted with inner products of the recorded inputs and the new input, and looks at these weights in small networks."
review: draft
---

## What it shows

- **Corollary 1** (dual form of a linear layer trained by gradient descent). A linear layer is a part of a neural network that is trained by gradient descent. Let $u_1,\dots,u_N$ be the inputs that reach this layer in the training, and $e_t$ the error signal at the output of the layer for the input $u_t$. For standard gradient descent $e_t$ is minus the learning rate times the gradient of the loss with respect to this output. If the weight matrix of the layer starts at $W_0$, it is $W=W_0+\sum_{t=1}^{N}e_tu_t^\top$ after the training. So its output on any input $u$ is
$$Wu=W_0u+\sum_{t=1}^{N}(u_t^\top u)\,e_t.$$
- **The count $N$** contains every input of the layer for which the loss is computed. With mini-batches it is the batch size times the number of iterations.
- **Proof.** Proposition 1 says that a sum of outer products $e_tu_t^\top$ acts on $u$ as the sum of the $e_t$ with the weights $u_t^\top u$. The corollary applies it to the sum of the updates. The authors call their proofs trivial.
- **Origin.** The authors write that "none of the mathematical results we'll discuss is novel". They name Aizerman et al. (1964) as the origin of the primal and the dual form of the perceptron, and say that the result is common in textbooks and in the literature on support vector machines, for a layer with one output. Their version is for a weight matrix inside a deep network (Sections 1 and 4).
- **No approximation.** The form holds exactly and for each linear layer by itself. The paper contrasts this with the approximation of a whole multilayer perceptron by a kernel machine (Section 4).
- If $u$ is orthogonal to all recorded inputs, the layer gives $W_0u$ (a remark in Section 3).
- The experiments record the inputs of the layers of small networks for image classification and of a recurrent language model, and show which training inputs have the largest weights $u_t^\top u$.

## Limits

- The dual form is not smaller than the layer. It stores $W_0$ and $N$ pairs of vectors, and its time and memory grow linearly with $N$. The authors call it "not a practical form for regular settings". For this reason the experiments are small.
- The $u_t$ and $e_t$ come from the training of the whole network. The corollary rewrites a layer after its training. It does not give a smaller network, and it says nothing about the training of another network.
- The corollary is about plain steps of gradient descent on the matrix. Weight decay, momentum and the bias of the layer do not occur in it.
- The form is not unique (a remark in Section 3), and the authors say that their analysis is not applicable to a network that is trained already (Section 6).
- What is said here was read in version 2 on arXiv, of June 2022: Sections 1 to 4, 5.1, 6 and 7 completely, and the other experiments only in part. The work of 1964 was not opened, and what is said about it is what this paper says.

> [!notation]
> - $N$ — the number of inputs of the layer during the training, counted with repetition; the paper writes `T`.
> - $u$ — an input of the layer. $u_t$ is the input number $t$ in the training. The paper writes `x`.
> - $e_t$ — the error signal at the output of the layer for the input $u_t$, with the learning rate and the minus sign in it.
