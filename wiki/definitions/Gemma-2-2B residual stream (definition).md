---
type: definition
kind: object
summary: The residual-stream activations of Gemma-2-2B at a token position, read at the layers of the Gemma Scope sparse autoencoders, on prompts that elicit the first letter of a token.
axis: data
source: "[[chanin2024absorption]]"
locator: "Section 4, Experimental setup"
review: draft
---

The **Gemma-2-2B residual stream** is the vector of the residual stream of the Gemma-2-2B language model at one token position of a prompt. The paper reads it on prompts of the first-letter task, in which in-context examples of the form "{token} has the first letter: {capitalized_first_letter}" end with a token whose first letter the model should output, and takes the activation at that token. The sparse autoencoders applied to it are the Gemma Scope residual-stream autoencoders of width 16k and 65k.

```quote
In the above prompt, we extract residual stream activations at the _dog token index. These activations are used both for LR probe training and for applying SAEs. [...] We use the base Gemma-2-2B model for most of our studies, along with the full set of Gemma Scope residual stream SAEs of width 16k and 65k released by Deepmind [19].
```

## Remarks

The paper uses a train and test split of 80 per cent and 20 per cent of the prompts and evaluates on the test split. It also trains its own sparse autoencoders on the first eight layers of Qwen2 0.5B and Llama 3.2 1B, which are a different data condition, not this one.

The Gemma Scope autoencoders were trained by DeepMind, and the paper does not report their optimizer or the text their training activations came from beyond naming the model and the residual stream. Statements that use this condition therefore leave the algorithm of the autoencoder training unreported.
