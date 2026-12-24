#pragma once
#ifdef __cplusplus
extern "C" {
#endif

// UTF-8 JSON. Invalid requests return NULL. Release each result once with oc_free.
char *oc_month(const char *json);
// Service requests return {"data": ...} or {"error": "..."}. Run network actions off the UI thread.
char *oc_service(const char *json);
void oc_free(char *result);

#ifdef __cplusplus
}
#endif
