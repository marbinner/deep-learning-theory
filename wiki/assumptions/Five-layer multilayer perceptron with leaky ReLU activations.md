---
type: assumption
summary: "The model is a five-layer multilayer perceptron with layer sizes 256, 128, 64 and 64, leaky rectified linear hidden units and a sigmoid output."
axis: architecture
source: "[[hermann2020what]]"
locator: "Section 4.3, Models"
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

The classifier is a five-layer multilayer perceptron with layer sizes $256, 128, 64$ and $64$, leaky rectified linear hidden units, and a sigmoid output.

```quote
We used 5-layer MLPs (layer sizes 256, 128, 64, and 64). Hidden-layer nonlinearities were leaky rectifiers; output was a sigmoid.
```

## Remarks

The paper describes the architecture in the Binary Features experiment of Section 4.3; the vision experiments of Sections 3 and 4.1–4.2 use AlexNet and ResNet-50 instead.
