---
type: paper
title: "Large Enough"
authors: [Mistral team]
year: 2024
venue: "Mistral AI blog"
url: https://mistral.ai/news/mistral-large-2407
aliases: ["Large Enough announcement", "Mistral Large 2 announcement"]
summary: "Mistral AI's announcement of Mistral Large 2, dated 24 July 2024: a 123-billion-parameter dense model with a 128k-token context, weights under the Mistral Research License and the benchmark scores of the release."
review: draft
---

## What it shows

- Mistral Large 2 has a 128k context window, supports dozens of languages including French, German, Spanish, Italian, Portuguese, Arabic, Hindi, Russian, Chinese, Japanese and Korean, and 80+ coding languages including Python, Java, C, C++, JavaScript and Bash ("Mistral Large 2").
- It "is designed for single-node inference with long-context applications in mind – its size of 123 billion parameters allows it to run at large throughput on a single node" ("Mistral Large 2").
- The weights are released under the Mistral Research License, which "allows usage and modification for research and non-commercial usages"; self-deployment for commercial use needs a Mistral Commercial License ("Mistral Large 2").
- On MMLU "the pretrained version achieves an accuracy of 84.0%, and sets a new point on the performance/cost Pareto front of open models" ("General performance").
- "We trained Mistral Large 2 on a very large proportion of code", following Codestral 22B and Codestral Mamba, and it "performs on par with leading models such as GPT-4o, Claude 3 Opus, and Llama 3 405B" ("Code & Reasoning").
- The new version was fine-tuned to be more cautious and to acknowledge when it cannot answer, and it is better at following precise instructions and at long multi-turn conversations ("Code & Reasoning", "Instruction following & Alignment").
- "The new Mistral Large 2 was trained on a large proportion of multilingual data", and excels in English, French, German, Spanish, Italian, Portuguese, Dutch, Russian, Chinese, Japanese, Korean, Arabic and Hindi ("Language diversity").
- It is trained to execute parallel and sequential function calls, and has enhanced retrieval skills ("Tool Use & Function Calling").
- "Weights for the instruct model are available" at `https://models.mistralcdn.com/mistral-large-2407/mistral-large-instruct-2407.tar` and on Hugging Face; the API name is `mistral-large-2407`, under the version 24.07 ("Try Mistral Large 2 on la Plateforme").

## Limits

- The post is an announcement, not a technical report: it gives the parameter count, the context window, the licence and benchmark scores, and no depth, width, feed-forward width, head counts, vocabulary, activation, normalization, position encoding, training tokens, optimizer, schedule, batch size or numerical precision. Those numbers are read from the configuration file of the released weights.
- The benchmarks are the ones the release reports, with the note that "all models were benchmarked through the same evaluation pipeline", except the "paper" row of MultiPL-E; nobody else has reproduced them here.
- The page as it stands is headed "[Deprecated] Large Enough" and opens with the notice that Mistral Large 2 is "no longer maintained and has been replaced by our latest, more powerful multimodal model", with a link to Mistral Large 4. The live page no longer carries the opening paragraph of the release, "Today, we are announcing Mistral Large 2, the new generation of our flagship model. Compared to its predecessor, Mistral Large 2 is significantly more capable in code generation, mathematics, and reasoning. It also provides a much stronger multilingual support, and advanced function calling capabilities.", which the Internet Archive's capture of 26 July 2024 has; the remaining sections are those of that capture, and the date in the page's metadata is 2024-07-24.
