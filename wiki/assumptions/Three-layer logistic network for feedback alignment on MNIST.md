---
type: assumption
summary: A fully connected three-layer network with 784 inputs and 1000 hidden and 10 output logistic units, with an adjustable input bias for each hidden and output unit.
axis: architecture
source: "[[lillicrap2014random]]"
locator: "Methods Summary, Task (2)"
review: draft
---

The MNIST experiments of the source use a fully connected three-layer network with $784$ inputs and $1000$ hidden and $10$ output units, with standard logistic sigmoid activations in both the hidden and output layers and an adjustable input bias for each hidden and output unit.


```quote
Task (2): A 784–1000–10 network with standard sigmoidal hidden and output units (i.e., $\sigma(x)=1/(1+\exp(-x))$) was trained to classify images of handwritten digits, 0–9.
Each unit had an adjustable input bias.
Standard 1-hot representation was used to code desired output.
The network was trained with 60,000 images from the standard MNIST dataset17, and performance was measured as the percentage of errors made on a held aside test set of 10,000 images.
```

## Remarks

The source calls this a `784–1000–10` network of logistic units. Its hidden and output units each have an adjustable input bias.
