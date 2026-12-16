---
type: assumption
summary: "The weights and biases of both networks are drawn from standard TensorFlow initializations, and the two training methods start from the same weights and biases."
axis: initialization
source: "[[mazumdar2019finding]]"
locator: "Appendix D and Section 5.2, Figure 3"
review: draft
---

The weights and biases of the generator and discriminator are initialized randomly using the standard TensorFlow initializations. In Figure 3 the two training methods, simultaneous gradient descent and local symplectic surgery, start from the same initialized weights and biases.

```quote
In Figure 3, we show the progression of the generator at $0$, $5000$, $12000$, and $20000$ iterations for a GAN initialized with the same weights and biases and then trained with A. simGD and B. LSS. [...] For the training of the GAN, we randomly initialize the weights and biases using the standard TensorFlow initializations.
```

## Remarks

- The source does not give the individual initializer names or scales in the text; it names the standard TensorFlow initializations and reports further runs from other initial conditions in Appendix D.
