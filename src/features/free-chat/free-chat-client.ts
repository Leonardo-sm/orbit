import type {
  FreeChatStreamEvent,
  FreeChatTurn,
  FreeConversation,
  FreeConversationMessage,
  DeleteFreeConversationPreview,
} from '@/app/orbit-client';

export type FreeChatClient = {
  createFreeConversation(input: { title: string; modelId: string }): Promise<FreeConversation>;
  deleteFreeConversation(conversationId: string): Promise<{ id: string }>;
  interruptFreeChat(conversationId: string): Promise<'interrupt_requested'>;
  listFreeConversationMessages(conversationId: string): Promise<FreeConversationMessage[]>;
  listFreeConversations(): Promise<FreeConversation[]>;
  previewDeleteFreeConversation(conversationId: string): Promise<DeleteFreeConversationPreview>;
  sendFreeChatMessage(
    input: { conversationId: string; content: string },
    onEvent: (event: FreeChatStreamEvent) => void,
  ): Promise<FreeChatTurn>;
  updateFreeConversationModel(input: { id: string; modelId: string }): Promise<FreeConversation>;
};
