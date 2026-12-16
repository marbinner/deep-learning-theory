---
type: result
summary: On ImageNet feedback alignment reaches 93.08 percent top-1 test error against 71.43 percent for backpropagation, and direct feedback alignment was not practically feasible to run.
rigor: empirical
provenance: published
source: "[[bartunov2018assessing]]"
locator: "Section 3.3 and Table 2"
assumes: ["[[ImageNet]]", "[[Fully connected and locally connected tanh networks]]", "[[Adam]]", "[[Uniform Xavier initialization]]"]
architectures: []
unreported: [objective, regime]
review: draft
---

On ImageNet, [[Feedback alignment]] reaches $93.08\%$ top-1 and $82.54\%$ top-5 test error, while backpropagation on the same locally connected architecture reaches $71.43\%$ top-1 and $49.07\%$ top-5 and a convolutional backpropagation network reaches $63.93\%$ top-1 and $40.17\%$ top-5. The source reports that all biologically motivated algorithms it tested performed very poorly on ImageNet relative to backpropagation. [[Direct feedback alignment]] was not trained on the large ImageNet networks: the source says maintaining a large fully connected feedback matrix from the output to every intermediate layer caused out-of-memory errors on a 16 GB GPU, so direct feedback alignment appears to require a modification or more GPU memory.

```quote
We note that FA demonstrated an improvement over TP, yet still performed much worse than BP. It was not practically feasible to run its sibling, DFA, on large networks such as one we used in our ImageNet experiments.
This was due to practical necessity of maintaining a large fully-connected feedback layer of weights from the output layer to each intermediate layer. Modern convolutional architectures tend to have very large activation dimensions, and the requirement for linear projections back to all of the neurons in the network is practically intractable: on a GPU with 16GB of onboard memory, we encountered out-of-memory errors when trying to initialize and train these networks using a Tensorflow implementation.
Thus, the DFA algorithm appears to require either modification or GPUs with more memory to run with large networks.
```

## Method

The source evaluates feedback alignment and related biologically motivated algorithms on the 1000-class ImageNet classification task with $224\times224$ images. The ImageNet networks are locally connected with a final softmax layer and use hyperbolic tangent units, optimized with Adam and initialized with the method of Glorot and Bengio, for 500 epochs with independent hyperparameter searches for each learning method; the final test errors are reported in Table 2. The source notes that the architecture search was guided by the target-propagation architectures and that feedback alignment results on ImageNet may improve with more thorough hyperparameter search.

## Remarks

- The source reports the convolutional backpropagation baseline at $63.93\%$ top-1 and says that its own BP and feedback-alignment networks are worse than convolutional networks because they do not use weight sharing.
- The source also reports that feedback alignment performed much worse than backpropagation even though it improved over target propagation on ImageNet.
- The statement that direct feedback alignment does not scale here is not a measured test error: the source did not obtain direct feedback alignment results on this benchmark because initializing its feedback layers exceeded the memory of a 16 GB GPU.
