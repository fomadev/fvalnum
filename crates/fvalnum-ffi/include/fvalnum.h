/*
 * Copyright (c) 2026 Fordima Inc. All rights reserved.
 * Licensed under the Fordima Public License (FPL) v1.0.
 * See the LICENSE file in the project root for full license information.
 */

/*
 * libfvalnum: C ABI of FvalNum Core 3.0.0.
 *
 * Strings are NUL-terminated UTF-8. Every function that returns
 * char* returns a JSON result or fault that must be released with
 * fvalnum_string_free(). options_json may be NULL (defaults).
 */

#ifndef FVALNUM_H
#define FVALNUM_H

#ifdef __cplusplus
extern "C" {
#endif

char *fvalnum_validate(const char *input, const char *options_json);

char *fvalnum_validate_country(const char *input, const char *iso2, const char *options_json);

char *fvalnum_get_supported_countries(void);

const char *fvalnum_version(void);

void fvalnum_string_free(char *ptr);

#ifdef __cplusplus
}
#endif

#endif /* FVALNUM_H */
