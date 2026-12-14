---
type: paper
title: "Build RAG and agent-based generative AI applications with new Amazon Titan Text Premier model, available in Amazon Bedrock"
authors: [Antje Barth]
year: 2024
venue: "AWS News Blog"
url: "https://web.archive.org/web/20240903223630/https://aws.amazon.com/blogs/aws/build-rag-and-agent-based-generative-ai-applications-with-new-amazon-titan-text-premier-model-available-in-amazon-bedrock/"
aliases: ["Titan Text Premier launch post", "Titan Text Premier announcement"]
summary: "The AWS News Blog launch post of 7 May 2024: Amazon Titan Text Premier became available in Amazon Bedrock that day, with a 32K-token context, custom fine-tuning in preview, and capability benchmarks against price-comparable models."
review: draft
---

The launch post is a post of the AWS News Blog, not a paper on arXiv. Its original address is `https://aws.amazon.com/blogs/aws/build-rag-and-agent-based-generative-ai-applications-with-new-amazon-titan-text-premier-model-available-in-amazon-bedrock/`; the `url` above is the Wayback Machine capture of 3 September 2024, which serves the post unchanged. The tool does not read aws.amazon.com, so `dlt verify` cannot compare its quotes with the post; they were copied from the rendered page and compared with it by hand.

## What it shows

- Announces Amazon Titan Text Premier as now available in Amazon Bedrock on 7 May 2024, the date of the post, the latest member of the Amazon Titan family of models following Titan Text Lite and Titan Text Express (opening paragraph).
- Says Titan Text Premier is the most advanced Titan LLM for text-based enterprise applications, with a maximum context length of 32K tokens, specifically optimized for enterprise use cases such as building retrieval augmented generation and agent-based applications with Knowledge Bases and Agents for Amazon Bedrock, pre-trained on multilingual text data but best suited for English-language tasks (model list).
- Says custom fine-tuning of Titan Text Premier with a customer's own data was in preview at launch, and that custom fine-tuning is available in preview in the AWS US East (N. Virginia) Region while the model itself is available in that Region (fine-tuning paragraph; "Now available").
- Says the model training data includes examples for tasks like summarization, Q&A, and conversational chat, and that the model has been optimized for integration with Knowledge Bases and Agents for Amazon Bedrock (RAG and agents sections).
- Reports evaluation results on public benchmarks against price-comparable models: 70.4% (5-shot) on MMLU, 64.6% (0-shot) on IFEval, 89.7% (5-shot) on RACE-H, 92.6% (10-shot) on HellaSwag, 77.9 F1 (3-shot) on DROP, 73.7% (3-shot CoT) on BIG-Bench Hard and 85.8% (5-shot) on ARC-Challenge (performance table).
- Links twice to the AWS AI Service Card for Amazon Titan Text Premier at `https://aws.amazon.com/machine-learning/responsible-machine-learning/titan-text-premier/` (built responsibly; more resources).

## Limits

- The post is a launch announcement, not a technical report: it gives no parameter count, no architecture beyond what the service card says, no training configuration, and no description of the pre-training data beyond the tasks its examples cover.
- The benchmark table compares the model with Gemini Pro 1.0 and GPT-3.5 on AWS's own evaluations; several cells for the comparison models are marked "not published".
- It says nothing about the weights being released or not released, and names no licence.
