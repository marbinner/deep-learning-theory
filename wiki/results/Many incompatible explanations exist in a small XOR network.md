---
type: result
summary: "On XOR, exhaustive circuit enumeration and extensive interpretation/mapping search (two candidate algorithms tested) in an MLP find 85 perfect circuits averaging 535.8 interpretations, 159 minimal mappings, and 159 + 45,543 abstractions."
rigor: empirical
provenance: published
source: "[[meloux2025everything]]"
locator: "Section 3, Figure 2"
assumes: ["[[XOR data (definition)]]", "[[Binary inputs with additive Gaussian noise]]", "[[Multilayer perceptron with two hidden layers of size 3]]"]
unreported: [objective, initialization, algorithm]
excludes: ["[[Identifiability of an explanation]]"]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Circuits and mechanistic interpretability]]"]
review: draft
---

In a [[Multilayer perceptron|multilayer perceptron]] with two hidden layers of size 3 trained on [[XOR data (definition)|XOR]], exhaustive enumeration of circuits together with an extensive search over interpretations and mappings (testing two candidate algorithms) finds many incompatible computational abstractions under both mechanistic interpretability strategies. In the where-then-what search, 85 circuits replicate the model's behaviour perfectly, and they have an average of 535.8 consistent logic-gate interpretations each. In the what-then-where search, testing two candidate algorithms already yields 159 perfect minimal mappings, with perfect mappings for both algorithms. Together the counts give $159 + 45{,}543$ computational abstractions, most of them incompatible. Under these criteria the explanation is therefore not unique: the result excludes [[Identifiability of an explanation]] in this setting.

```quote
In this example, for the what-then-where strategy, we only test two candidate algorithms but find 159 perfect minimal mappings within the neural network activations, with perfect mappings for both algorithms. Therefore, the algorithm is not unique and, for a given algorithm, its localization is not unique. For the where-then-what strategy, we find 85 unique circuits with perfect accuracy, with an average of 535.8 logic gate interpretations (consistent mappings) per circuit. Therefore, the localization is not unique, and for a given circuit, the interpreted algorithm is not unique. Overall, in this example, we obtain 159 + 45,543 computational abstractions, most of which are incompatible. This is a serious identifiability problem as there is no clear and consensual criterion to decide among all these explanations.
```

## Method

The model is the small XOR network of [[Multilayer perceptron with two hidden layers of size 3]], trained on binary inputs of 0 or 1 with additive Gaussian noise of a fixed standard deviation and a single logit output to produce XOR behaviour (Section 3). In the circuit-first search, every subset of the computational graph is tried by running it as a standalone network with every node and edge outside it removed, and a subset is a perfect circuit when its circuit error on XOR validation data is zero. For each perfect circuit, interpretations are searched recursively layer by layer: each neuron is mapped to a logic gate whose outputs are consistent with its activation, ignoring value relabelling; the paper notes that this undercounts interpretations because it does not map one logic gate to multiple low-level neurons. In the algorithm-first search, all Boolean formulas of parse-tree depth at most 3 using AND, OR and negation are enumerated, giving 56 XOR-equivalent algorithms, but the experiment tests only two candidate algorithms; mappings between neuron subsets and the intermediate gates are scored by intervention interchange accuracy (IIA), a mapping is perfect when IIA is 1, and it is minimal when no other perfect mapping has a larger image under set inclusion.

## Remarks

The count of 159 perfect minimal mappings is for the two candidate algorithms tested, not for all 56 enumerated XOR-equivalent algorithms. The paper reports the XOR experiment as a single small network and does not report its training loss, initialization, optimizer or number of training samples in the main text; Section 4 repeats the experiment with different seeds and wider networks.
