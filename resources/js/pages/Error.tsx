import { Button, Card, Heading, Text } from '@fluxui-dev/react';

interface Props {
    error: {
        status: number;
        message: string;
    };
}

export default function Error({ error }: Props) {
    return (
        <div className="flex min-h-screen items-center justify-center p-6">
            <Card className="w-full max-w-md space-y-6 text-center">
                <div>
                    <Heading size="xl" level={1}>
                        {error.status}
                    </Heading>
                    <Text>{error.message}</Text>
                </div>
                <Button href="/" className="w-full">
                    Back to the course list
                </Button>
            </Card>
        </div>
    );
}
