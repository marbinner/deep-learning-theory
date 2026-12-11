---
type: result
summary: Clamping a feature of Claude 3 Sonnet's sparse autoencoder to a high or low value changes its behaviour in ways consistent with the feature's interpretation.
rigor: empirical
provenance: published
source: "[[templeton2024scaling]]"
locator: "Section 2.1.2 and Section 2.2.1"
assumes: ["[[Sparse autoencoder]]", "[[Next-token prediction on text]]", "[[Causal language modeling on natural text]]"]
architectures: ["[[Transformers]]"]
unreported: [data, initialization, regime]
about: ["[[Sparse autoencoders]]"]
review: draft
---

Clamping the activation of a feature of Claude 3 Sonnet's sparse autoencoder to a value above its maximum, or to a negative value, during the forward pass changes the model's output in a way that matches the feature's interpretation: clamping the Golden Gate Bridge feature to ten times its maximum makes the model identify itself as the bridge, clamping the transit infrastructure feature makes it mention a bridge, and clamping the code error feature makes it hallucinate an error in correct code or, with an extra “>>>” at the end of the prompt and a large negative clamp, rewrite buggy code without the bug, a behaviour the source says is sensitive to the details of the prompt. The source reports that steering is effective on the model's demeanor, preferences, stated goals and biases, and that it can induce specific errors and circumvent the model's safeguards.

```quote
Next, to demonstrate whether our interpretations of features accurately describe their influence on model behavior, we experiment with feature steering, where we “clamp” specific features of interest to artificially high or low values during the forward pass (see Methodological Details for implementation details). [...] We find that feature steering is remarkably effective at modifying model outputs in specific, interpretable ways. It can be used to modify the model’s demeanor, preferences, stated goals, and biases; to induce it to make specific errors; and to circumvent model safeguards (see also Safety-Relevant Features). We find this compelling evidence that our interpretations of features line up with how they are used by the model.
```

## Method

The autoencoders are the 1M, 4M and 34M feature ones trained on the middle-layer residual stream of Claude 3 Sonnet. Steering runs the model on a prompt in the "Human:"/"Assistant:" format, sets the chosen feature's activation to a fixed multiple of its maximum observed value, positive or negative, at the positions the source chooses, and samples the continuation. The source checks the continuation against the feature's interpretation from its activating examples.

## Remarks

The source says that the features' interpretations are formed only from the contexts in which they activate, and that the steering is evidence that the interpretations capture how the model uses the features. It says that the code-rewriting effect of the clamp is sensitive to the details of the prompt, and that the features are found in the middle layer, so the result says nothing about features that exist only in other layers. The existence of a feature that responds to a concept does not show that the model uses it in its ordinary behaviour; the source makes that point about the safety-relevant features in its Section 6.