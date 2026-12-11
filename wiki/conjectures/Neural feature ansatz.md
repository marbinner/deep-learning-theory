---
type: conjecture
summary: The Gram matrix of the weights of every layer of a trained deep fully connected network is proportional to the average gradient outer product of the network with respect to that layer's input.
status: open
provenance: published
source: "[[radhakrishnan2022mechanism]]"
locator: "Section 2, Deep Neural Feature Ansatz"
assumes: ["[[Gradient descent (definition)]]", "[[Bias-free fully connected ReLU network]]"]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Average gradient outer product]]"]
review: draft
---

Let $f$ be a depth-$L$ fully connected neural network with ReLU activation, trained on the training sample by gradient descent, and let $W^{(l)}$ be the weight matrix of layer $l$. The **neural feature ansatz** (NFA), called the Deep Neural Feature Ansatz in the source, says that throughout training the [[Neural feature matrix|neural feature matrix]] of every layer is proportional to the [[Average gradient outer product (definition)|average gradient outer product]] of the sub-network above that layer, taken with respect to the input of that layer:

$$W^{(l)\top} W^{(l)} \;\propto\; \frac{1}{n} \sum_{i=1}^{n} \nabla g^{(l)}(h_i^{(l)})\, \nabla g^{(l)}(h_i^{(l)})^\top,$$

where $h_i^{(l)}$ is the input of layer $l$ for the $i$-th training example and $g^{(l)}$ the sub-network of $f$ that maps it to the output. The later restatement of the ansatz measures the alignment by the cosine similarity of the two matrices flattened to vectors and asks that it be close to $1$ ([[beaglehole2024average]]); proportionality is the same statement at correlation exactly $1$.

```quote
Our main insight, the Deep Neural Feature Ansatz, is that deep networks learn features by implementing the above approach for feature selection. Mathematically stated, we posit that the NFM of any layer of a trained network is proportional to the average gradient outer product of the network taken with respect to the input to this layer. [...] where $\nabla f_{i}(h_{i}(x_{p}))$ denotes the gradient of $f_{i}$ with respect to $h_{i}(x_{p})$.
```

> [!notation]
> - $g^{(l)}$ — the sub-network of the trained network that maps the input of layer $l$ to the output; the gradients in the ansatz are of $g^{(l)}$ with respect to that input. The source writes it `f_i`.
> - $h_i^{(l)}$ — the input of layer $l$ of the network for the $i$-th training example. The source writes it `h_i(x_p)`.

## Remarks

- The ansatz is a conjecture about networks trained by gradient descent in general; what is proved is a list of limits. [[The neural feature ansatz holds for a deep ReLU network with a fixed first layer and infinite later widths]] proves it for a deep ReLU network with the first layer fixed and arbitrary, Gaussian inputs, the gradient independence ansatz, and the widths of the layers above the first sent to infinity, applied layer by layer; [[The first gradient step from zero weights makes the gradient outer product proportional to the weight Gram matrix]] proves exact proportionality after one step from zero initialization. For a finite network trained to convergence, the sources report correlations: a median above $0.85$ across layers on 121 tabular tasks and above $0.97$ for the first layer on four CelebA tasks ([[radhakrishnan2022mechanism]]), and about $0.74$ at the end of training for MLP and ResNet with small initialization ([[beaglehole2024average]]).
- The alignment is strongest where feature learning is argued to occur: finite width and initialization near zero ([[radhakrishnan2022mechanism]], Appendix Figs. 10 and 11).
- The ansatz says what the weight Gram matrix equals, not what the network computes: it is a statement about the geometry of the layer's weights, and the kernel machines built on it ([[Recursive feature machine]], [[Deep recursive feature machine]]) read it as a procedure for feature learning available to any predictor.
- The source states the ansatz for scalar-output networks and notes that for multi-dimensional outputs the right-hand side is the Jacobian Gram matrix; the restatement of [[beaglehole2024average]] writes the gradients as the transposed Jacobian columns, as in the [[Average gradient outer product (definition)]].