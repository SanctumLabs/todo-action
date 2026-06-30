.PHONY: act
act: ## Run Github actions locally to test
  act -W .github/workflows/dev.yaml

