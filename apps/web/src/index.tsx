import { MutationCache, QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { ApiError, describe } from "@web/api/client";
import { subscribeToken } from "@web/auth/token";
import { ErrorBoundary } from "@web/components/Error/ErrorBoundary";
import { Notices, notify } from "@web/components/Shell/Notices";
import { UpdateNotice } from "@web/components/UpdateNotice/UpdateNotice";
import { applyPreferences } from "@web/preferences";
import { startPwa } from "@web/pwa/release";
import { AppRouter } from "@web/routes";
import React from "react";
import ReactDOM from "react-dom/client";
import { BrowserRouter } from "react-router-dom";

const RETRIES = 2;

const queryClient = new QueryClient({
  defaultOptions: {
    queries: {
      // Changes from other devices show when the person comes back to the window.
      staleTime: 10_000,
      // Asking again does not change an answer the server gave.
      retry: (failures, error) =>
        failures < RETRIES && !(error instanceof ApiError && error.status < 500),
    },
  },
  mutationCache: new MutationCache({
    onError: (error, _input, _result, mutation) => {
      // A quiet one shows its own failures.
      if (!mutation.meta?.quiet) notify(describe(error));
    },
  }),
});

// Nothing of one account may show for the next one.
subscribeToken(() => queryClient.clear());

applyPreferences();

const container = document.getElementById("root");
if (container) {
  ReactDOM.createRoot(container).render(
    <React.StrictMode>
      <QueryClientProvider client={queryClient}>
        <BrowserRouter>
          <ErrorBoundary>
            <AppRouter />
          </ErrorBoundary>
          <UpdateNotice />
          <Notices />
        </BrowserRouter>
      </QueryClientProvider>
    </React.StrictMode>
  );
}

startPwa();
