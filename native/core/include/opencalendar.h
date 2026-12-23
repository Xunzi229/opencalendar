#pragma once
#ifdef __cplusplus
extern "C" {
#endif

// UTF-8 JSON. Invalid requests return NULL. Release each result once with oc_free.
char *oc_month(const char *json);
void oc_free(char *result);

#ifdef __cplusplus
}
#endif
