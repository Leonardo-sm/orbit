import { createFileRoute, Navigate } from '@tanstack/react-router';

export const Route = createFileRoute('/chats')({
  component: ChatsRedirect,
});

function ChatsRedirect() {
  return <Navigate replace to="/" />;
}
